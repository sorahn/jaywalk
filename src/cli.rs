use clap::Parser;
use jaywalk::repository::Comparison;
use std::path::{Path, PathBuf};

#[derive(Clone, Parser, serde::Serialize, serde::Deserialize)]
#[command(about = "Jaywalk: a native Git and Jujutsu diff viewer", version = jaywalk::version::DISPLAY)]
pub(crate) struct Arguments {
    /// Repository directory. Omit it to open the welcome page; use . for this directory.
    #[arg(value_name = "DIRECTORY")]
    pub(crate) directory: Option<PathBuf>,
    /// Open a read-only Git repository using an SSH config host and path.
    #[arg(long, value_name = "HOST:PATH", conflicts_with_all = ["directory", "diff"])]
    #[serde(default)]
    pub(crate) ssh: Option<String>,
    // Internal launch intent survives normalization and single-instance forwarding.
    #[arg(skip)]
    #[serde(default)]
    pub(crate) welcome: bool,
    #[arg(long, conflicts_with = "diff")]
    pub(crate) base: Option<String>,
    #[arg(long, default_value = "@", conflicts_with = "diff")]
    pub(crate) tip: String,
    /// Compare two files or directory trees, without requiring a repository.
    #[arg(long, num_args = 2, value_names = ["LEFT", "RIGHT"])]
    pub(crate) diff: Option<Vec<PathBuf>>,
    #[arg(skip)]
    #[serde(default)]
    pub(crate) difftool: Option<jaywalk::difftool::Capture>,
    /// Wait until the launched window closes (required for temporary diff inputs).
    #[arg(long)]
    pub(crate) wait: bool,
    #[arg(long)]
    pub(crate) inspect: bool,
    /// Machine-readable release version for the bundle builder.
    #[arg(long, hide = true)]
    #[serde(default)]
    pub(crate) package_version: bool,
    /// Source identity for release-manifest verification.
    #[arg(long, hide = true)]
    #[serde(default)]
    pub(crate) build_revision: bool,
    /// Offline publisher capability check used by release validation.
    #[arg(long, hide = true)]
    #[serde(default)]
    pub(crate) hosting_capabilities: bool,
    /// Keep the GUI attached to this terminal (useful for debugging).
    #[arg(long)]
    pub(crate) foreground: bool,
    // A bundled executable reached through jw still needs normal CLI detachment.
    #[arg(long, hide = true)]
    pub(crate) terminal_launch: bool,
    #[arg(long, hide = true)]
    pub(crate) instance_server: bool,
    #[arg(long)]
    pub(crate) file: Option<String>,
    /// Read settings from this TOML file instead of the default config path.
    #[arg(long)]
    pub(crate) config: Option<PathBuf>,
}

impl Arguments {
    pub(crate) fn directory(&self) -> &Path {
        self.directory.as_deref().unwrap_or(Path::new("."))
    }
    /// A captured Git producer has a repository identity even though its diff
    /// bytes live in temporary directories. Anonymous external inputs do not.
    pub(crate) fn interface_repository(&self) -> Option<&Path> {
        if self.welcome || self.ssh.is_some() {
            return None;
        }
        if let Some(capture) = &self.difftool {
            return Some(&capture.repository);
        }
        self.diff.is_none().then(|| self.directory())
    }
    pub(crate) fn capture_ssh(
        mut self,
        control: &jaywalk::accounts::Control,
    ) -> Result<
        (
            Self,
            Option<std::sync::Arc<jaywalk::ssh_repository::Snapshot>>,
        ),
        String,
    > {
        let Some(address) = &self.ssh else {
            return Ok((self, None));
        };
        let address = jaywalk::ssh_repository::Address::parse(address)?;
        let snapshot = std::sync::Arc::new(jaywalk::ssh_repository::Snapshot::capture(
            &address, control,
        )?);
        self.directory = Some(snapshot.root());
        Ok((self, Some(snapshot)))
    }
    pub(crate) fn comparison_with_limit(
        &self,
        limit: jaywalk::text_content::TextLimit,
    ) -> std::result::Result<Comparison, String> {
        match &self.diff {
            Some(paths) => {
                let comparison = jaywalk::external::ExternalContents::comparison_with_limit(
                    &paths[0], &paths[1], limit,
                )?;
                match &self.difftool {
                    Some(capture) => capture.bind(comparison),
                    None => Ok(comparison),
                }
            }
            None => Comparison::load_with_limit(
                self.directory(),
                self.base.as_deref(),
                &self.tip,
                limit,
            ),
        }
    }
}

impl Arguments {
    /// Resolve client cwd and aliases before crossing the process boundary.
    pub(crate) fn normalize(&mut self) -> Result<(), String> {
        let directory = std::env::current_dir()
            .map_err(|error| format!("Could not resolve the launch directory: {error}"))?;
        self.normalize_at(&directory)
    }
    fn normalize_at(&mut self, directory: &Path) -> Result<(), String> {
        if let Some(address) = &mut self.ssh {
            jaywalk::ssh_repository::Address::parse(address)?;
            *address = address.trim().to_owned();
            self.welcome = false;
            if let Some(config) = &mut self.config {
                *config = std::fs::canonicalize(directory.join(&*config)).map_err(|error| {
                    format!("Could not open settings {}: {error}", config.display())
                })?;
            }
            return Ok(());
        }
        if self.directory.is_none()
            && self.diff.is_none()
            && self.base.is_none()
            && self.tip == "@"
            && self.file.is_none()
            && !self.inspect
        {
            self.welcome = true;
        }
        let canonical = |path: &Path| {
            let resolved = if path.is_absolute() {
                path.to_owned()
            } else {
                directory.join(path)
            };
            std::fs::canonicalize(&resolved)
                .map_err(|error| format!("Could not open {}: {error}", resolved.display()))
        };
        self.directory = Some(canonical(self.directory())?);
        if self.diff.is_none() && !self.welcome {
            if let Some(root) = self
                .directory()
                .ancestors()
                .find(|path| path.join(".jj").is_dir() || path.join(".git").exists())
            {
                self.directory = Some(root.to_owned());
            } else if self.base.is_none() && self.tip == "@" && self.file.is_none() {
                // A bare launch outside a repository is a normal welcome state.
                self.welcome = true;
            }
        }
        if let Some(paths) = &mut self.diff {
            if paths.len() != 2 {
                return Err("A diff launch requires two input paths.".into());
            }
            for path in paths {
                let input = if path.is_absolute() {
                    path.clone()
                } else {
                    directory.join(&*path)
                };
                *path = jaywalk::external::normalize_input(&input)?;
            }
        }
        if let Some(config) = &mut self.config {
            *config = canonical(config)?;
        }
        Ok(())
    }
}

impl Arguments {
    pub(crate) fn for_repository(&self, directory: PathBuf) -> Self {
        let mut arguments = self.clone();
        arguments.directory = Some(directory);
        arguments.welcome = false;
        arguments.ssh = None;
        arguments.diff = None;
        arguments.difftool = None;
        arguments.base = None;
        arguments.tip = "@".into();
        arguments.file = None;
        arguments.wait = false;
        arguments
    }
    pub(crate) fn for_ssh(&self, address: String) -> Self {
        let mut arguments = self.for_repository(self.directory().to_owned());
        arguments.directory = None;
        arguments.ssh = Some(address);
        arguments
    }
    pub(crate) fn for_welcome(&self) -> Self {
        let mut arguments = self.for_repository(self.directory().to_owned());
        arguments.welcome = true;
        arguments
    }
}

#[cfg(test)]
mod welcome_tests {
    use super::Arguments;
    use clap::Parser;
    #[test]
    fn bare_launch_stays_welcome_inside_a_repository_and_dot_is_explicit() {
        let root = std::env::temp_dir().join(format!("jw-bare-launch-{}", std::process::id()));
        std::fs::create_dir_all(root.join(".jj")).unwrap();
        let mut bare = Arguments::parse_from(["jaywalk"]);
        bare.normalize_at(&root).unwrap();
        assert!(bare.welcome);
        let serialized = serde_json::to_vec(&bare).unwrap();
        let mut forwarded: Arguments = serde_json::from_slice(&serialized).unwrap();
        forwarded.normalize_at(&std::env::temp_dir()).unwrap();
        assert!(forwarded.welcome);
        let mut explicit = Arguments::parse_from(["jaywalk", "."]);
        explicit.normalize_at(&root).unwrap();
        assert!(!explicit.welcome);
        assert_eq!(explicit.directory(), std::fs::canonicalize(&root).unwrap());
        assert!(explicit.for_welcome().welcome);
        let mut target = Arguments::parse_from(["jaywalk", "--base", "main"]);
        target.normalize_at(&root).unwrap();
        assert!(!target.welcome);
        std::fs::write(root.join("left"), "before").unwrap();
        std::fs::write(root.join("right"), "after").unwrap();
        let mut diff = Arguments::parse_from(["jaywalk", "--diff", "left", "right"]);
        diff.normalize_at(&root).unwrap();
        assert!(!diff.welcome);
        assert_eq!(
            diff.diff.as_ref().unwrap()[0],
            std::fs::canonicalize(root.join("left")).unwrap()
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn repository_free_launches_show_welcome_but_explicit_comparisons_keep_their_errors() {
        let root = std::env::temp_dir().join(format!("jw-welcome-cli-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let mut plain = Arguments::parse_from([std::ffi::OsStr::new("jaywalk"), root.as_os_str()]);
        plain.normalize().unwrap();
        assert!(plain.welcome);
        let mut explicit = plain.for_repository(root.clone());
        explicit.base = Some("main".into());
        explicit.normalize().unwrap();
        assert!(!explicit.welcome);
        assert!(
            explicit
                .comparison_with_limit(jaywalk::text_content::TextLimit::default())
                .is_err()
        );
        std::fs::create_dir_all(root.join("repo/.jj")).unwrap();
        std::fs::create_dir_all(root.join("repo/src")).unwrap();
        let mut repo = plain.for_repository(root.join("repo/src"));
        repo.normalize().unwrap();
        assert!(!repo.welcome);
        assert_eq!(
            repo.directory(),
            std::fs::canonicalize(root.join("repo")).unwrap()
        );
        assert!(repo.for_welcome().welcome);
        assert!(repo.for_welcome().base.is_none());
        assert!(Arguments::try_parse_from(["jaywalk", "--welcome"]).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
