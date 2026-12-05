//! Read-only Git snapshots acquired over the user's OpenSSH configuration.
use crate::accounts::Control;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

const BUNDLE_LIMIT: u64 = 512 * 1024 * 1024;
const DIFF_LIMIT: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    host: String,
    path: String,
}

impl Address {
    pub fn parse(value: &str) -> Result<Self, String> {
        let (host, path) = value
            .trim()
            .split_once(':')
            .ok_or("Enter an SSH host and path, for example devbox:~/src/project.")?;
        let valid_part = |part: &str| {
            !part.is_empty()
                && !part.starts_with('-')
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
        };
        let valid_host = match host.split_once('@') {
            Some((user, hostname)) => valid_part(user) && valid_part(hostname),
            None => valid_part(host),
        };
        if !valid_host || path.is_empty() || path.chars().any(char::is_control) {
            return Err("Use a hostname or SSH config alias and a valid repository path.".into());
        }
        Ok(Self {
            host: host.into(),
            path: path.into(),
        })
    }

    fn command(&self, body: &str) -> Result<(Command, File), String> {
        let mut command = crate::tools::command("ssh")?;
        command.args([
            "-T",
            "-oBatchMode=yes",
            "-oStrictHostKeyChecking=yes",
            "-oConnectTimeout=10",
            "-oServerAliveInterval=5",
            "-oServerAliveCountMax=2",
            "-oClearAllForwardings=yes",
            "-oForwardAgent=no",
            "--",
            &self.host,
            "sh -s",
        ]);
        let quote = |value: &str| format!("'{}'", value.replace('\'', "'\\''"));
        let path = if self.path == "~" {
            "\"$HOME\"".to_owned()
        } else if let Some(relative) = self.path.strip_prefix("~/") {
            format!("\"$HOME\"/{}", quote(relative))
        } else if self.path.starts_with('/') {
            quote(&self.path)
        } else {
            format!("./{}", quote(&self.path))
        };
        // Feed POSIX shell source over stdin so the remote login shell only
        // parses the constant "sh -s", regardless of its own quoting rules.
        let script = format!(
            "set -eu\nexport GIT_OPTIONAL_LOCKS=0\nunset CDPATH\ncd -- {path}\n\
             root=$(git rev-parse --show-toplevel)\ncd -- \"$root\"\n{body}\n"
        );
        let mut input = tempfile::tempfile().map_err(io_error)?;
        input.write_all(script.as_bytes()).map_err(io_error)?;
        std::io::Seek::rewind(&mut input).map_err(io_error)?;
        Ok((command, input))
    }
}

pub struct Snapshot {
    storage: tempfile::TempDir,
}

impl Snapshot {
    pub fn capture(address: &Address, control: &Control) -> Result<Self, String> {
        let storage = tempfile::tempdir().map_err(io_error)?;
        let bundle = storage.path().join("history.bundle");
        let repo = storage.path().join("repository");
        let (mut command, input) = address.command(
            "if [ -e .jj ]; then echo 'This SSH prototype supports plain Git repositories.' >&2; exit 1; fi\n\
             git bundle create - --branches --tags --remotes HEAD",
        )?;
        run(&mut command, Some(input), &bundle, BUNDLE_LIMIT, control)
            .map_err(|error| format!("Could not fetch SSH Git history: {error}"))?;
        let log = storage.path().join("git-output");
        let git = || -> Result<Command, String> {
            let mut command = crate::tools::command("git")?;
            command
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .args([
                    "-c",
                    "core.hooksPath=/dev/null",
                    "-c",
                    "core.autocrlf=false",
                ]);
            Ok(command)
        };
        run(
            git()?.args(["init", "-q", "--template="]).arg(&repo),
            None,
            &log,
            DIFF_LIMIT,
            control,
        )?;
        run(
            git()?
                .current_dir(&repo)
                .args(["fetch", "-q", "--no-tags", "--update-head-ok"])
                .arg(&bundle)
                .args([
                    "HEAD",
                    "+refs/heads/*:refs/heads/*",
                    "+refs/tags/*:refs/tags/*",
                    "+refs/remotes/*:refs/remotes/*",
                ]),
            None,
            &log,
            DIFF_LIMIT,
            control,
        )?;
        run(
            git()?
                .current_dir(&repo)
                .args(["checkout", "-q", "--detach", "FETCH_HEAD"]),
            None,
            &log,
            DIFF_LIMIT,
            control,
        )?;
        let head = crate::git::resolve(&repo, "HEAD")?;
        if !matches!(head.len(), 40 | 64) || !head.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("Invalid SSH repository HEAD.".into());
        }

        let patches = storage.path().join("working.diff");
        let (mut command, input) = address.command(&format!(
            r#"if [ "$(git rev-parse HEAD)" != '{head}' ]; then
  echo 'Remote HEAD changed during capture. Refresh to try again.' >&2
  exit 1
fi
git -c core.quotePath=true diff --no-color --no-ext-diff --no-textconv --no-renames \
  --no-relative --ignore-submodules=all --binary --src-prefix=a/ --dst-prefix=b/ '{head}' --
printf '\000'
git ls-files --others --exclude-standard -z | xargs -0 sh -c '
  for path do
    if [ ! -f "$path" ] && [ ! -L "$path" ]; then continue; fi
    status=0
    git -c core.quotePath=true diff --no-index --no-color --no-ext-diff --no-textconv \
      --binary --src-prefix=a/ --dst-prefix=b/ -- /dev/null "$path" || status=$?
    if [ "$status" -gt 1 ]; then exit "$status"; fi
  done
' sh
if [ "$(git rev-parse HEAD)" != '{head}' ]; then
  echo 'Remote HEAD changed during capture. Refresh to try again.' >&2
  exit 1
fi"#,
        ))?;
        run(&mut command, Some(input), &patches, DIFF_LIMIT, control)
            .map_err(|error| format!("Could not fetch SSH working changes: {error}"))?;
        let bytes = std::fs::read(&patches).map_err(io_error)?;
        let separator = bytes
            .iter()
            .position(|byte| *byte == 0)
            .ok_or("The SSH working tree response was incomplete.")?;
        for patch in [&bytes[..separator], &bytes[separator + 1..]] {
            if patch.is_empty() {
                continue;
            }
            let mut input = tempfile::tempfile().map_err(io_error)?;
            input.write_all(patch).map_err(io_error)?;
            std::io::Seek::rewind(&mut input).map_err(io_error)?;
            run(
                git()?.current_dir(&repo).args([
                    "apply",
                    "--index",
                    "--binary",
                    "--whitespace=nowarn",
                    "-",
                ]),
                Some(input),
                &log,
                DIFF_LIMIT,
                control,
            )
            .map_err(|error| format!("Could not reconstruct SSH working changes: {error}"))?;
        }
        std::fs::remove_file(bundle).map_err(io_error)?;
        std::fs::remove_file(patches).map_err(io_error)?;
        std::fs::remove_file(log).map_err(io_error)?;
        Ok(Self { storage })
    }

    pub fn root(&self) -> std::path::PathBuf {
        self.storage.path().join("repository")
    }
}

fn run(
    command: &mut Command,
    input: Option<File>,
    output: &Path,
    limit: u64,
    control: &Control,
) -> Result<(), String> {
    control.check().map_err(|error| error.to_string())?;
    let stdout = File::create(output).map_err(io_error)?;
    let stderr = tempfile::tempfile().map_err(io_error)?;
    let mut child = command
        .stdin(input.map_or_else(Stdio::null, Stdio::from))
        .stdout(stdout.try_clone().map_err(io_error)?)
        .stderr(stderr.try_clone().map_err(io_error)?)
        .spawn()
        .map_err(io_error)?;
    let outcome = (|| loop {
        control.check().map_err(|error| error.to_string())?;
        let status = child.try_wait().map_err(io_error)?;
        if stdout.metadata().map_err(io_error)?.len() > limit
            || stderr.metadata().map_err(io_error)?.len() > 1024 * 1024
        {
            return Err("SSH snapshot exceeded its transfer limit.".into());
        }
        if let Some(status) = status {
            return Ok(status);
        }
        std::thread::sleep(Duration::from_millis(25));
    })();
    let status = match outcome {
        Ok(status) => status,
        Err(error) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error);
        }
    };
    if !status.success() {
        let mut stderr = stderr;
        std::io::Seek::rewind(&mut stderr).map_err(io_error)?;
        let mut bytes = Vec::new();
        stderr
            .take(4096)
            .read_to_end(&mut bytes)
            .map_err(io_error)?;
        return Err(format!(
            "{status}: {}",
            String::from_utf8_lossy(&bytes).trim()
        ));
    }
    Ok(())
}

fn io_error(error: std::io::Error) -> String {
    error.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ssh_config_aliases_and_literal_shell_paths() {
        let address = Address::parse("reviewer@devbox:~/my repo/a';$b").unwrap();
        assert_eq!(address.host, "reviewer@devbox");
        let (_, mut input) = address.command("true").unwrap();
        let mut script = String::new();
        input.read_to_string(&mut script).unwrap();
        assert!(script.contains("cd -- \"$HOME\"/'my repo/a'\\'';$b'"));
        for invalid in [
            "-F:/repo",
            "user@-host:/repo",
            "host:",
            "host:/a\nb",
            "host path:/repo",
        ] {
            assert!(Address::parse(invalid).is_err(), "{invalid:?}");
        }
    }
}
