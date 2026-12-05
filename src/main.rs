extern crate gpui_kit as gpui;

use clap::Parser;
use gpui::*;
use jaywalk::settings_reload::SettingsSource;

mod about;
mod account_picker;
mod account_ui;
mod appearance;
mod cli;
mod command_ui;
mod command_usage;
mod feedback;
#[cfg(feature = "profiling")]
mod frame_profile;
mod hosting_ui;
mod instance;
mod interface_state;
mod preferences_ui;
mod preferences_window;
mod recents;
mod settings_service;
mod theme_service;
mod windows;
use cli::Arguments;
mod launcher;
mod picker_ui;
mod platform;
mod spacing;
mod updater;
mod viewer;
use viewer::Viewer;

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> std::result::Result<(), String> {
    let mut arguments = Arguments::parse();
    if arguments.hosting_capabilities {
        println!(
            "{}",
            serde_json::json!({"github_browser": jaywalk::accounts::publisher::github_configured()})
        );
        return Ok(());
    }
    if arguments.build_revision {
        println!("{}", jaywalk::version::REVISION);
        return Ok(());
    }
    if arguments.package_version {
        println!("{}", jaywalk::version::PACKAGE);
        return Ok(());
    }
    arguments.normalize()?;
    if let Some(inputs) = &arguments.diff
        && let Some(capture) =
            jaywalk::difftool::Capture::try_capture(inputs, &instance::directory()?)?
    {
        arguments.diff = Some(capture.paths(&instance::directory()?).to_vec());
        // Only the final callback may wait for the viewer; earlier callbacks
        // must return so Git can deliver the remaining files.
        arguments.wait = arguments.wait && capture.grouped && capture.received == capture.total;
        arguments.difftool = Some(capture);
    }
    if arguments.inspect {
        let (arguments, _snapshot) = arguments.capture_ssh(&jaywalk::accounts::Control::new(
            std::time::Duration::from_secs(90),
        ))?;
        let settings = SettingsSource::resolve(arguments.config.as_deref())?.read()?;
        let comparison = arguments.comparison_with_limit(
            jaywalk::text_content::TextLimit::from_mib(settings.diff.max_text_file_size_mb)?,
        )?;
        println!(
            "{} changed files\nbase {}\ntip {}\noperation {}",
            comparison.files().len(),
            comparison.base(),
            comparison.tip(),
            comparison.operation()
        );
        return Ok(());
    }
    let settings = SettingsSource::resolve(arguments.config.as_deref())?.read()?;
    let directory = instance::directory()?;
    if !arguments.instance_server {
        if instance::forward(&directory, &arguments)? {
            return Ok(());
        }
        if !arguments.foreground
            && (arguments.wait || arguments.terminal_launch || !platform::is_app_bundle())
        {
            launcher::launch(arguments.config.as_deref())?;
            return instance::wait_for_server(&directory, &arguments);
        }
    }
    let Some(server) = instance::Server::claim(&directory)? else {
        // Concurrent CLI launchers can race to spawn a server. Only the lock
        // winner owns a GUI; every original launcher forwards its own request.
        return if arguments.instance_server {
            Ok(())
        } else {
            instance::wait_for_server(&directory, &arguments)
        };
    };
    let recent_path = jaywalk::recent::RecentStore::default_path()?;
    let recent_store = jaywalk::recent::RecentStore::load(recent_path.clone())
        .unwrap_or_else(|error| jaywalk::recent::RecentStore::preserve_failed(recent_path, error));
    let receiver = server.start();
    let initial = (!arguments.instance_server)
        .then(|| windows::PreparedWindow::load(arguments.clone(), settings.clone()));
    let reopen_arguments = arguments.for_welcome();
    let scrollbar_preference = platform::read_scrollbar_preference();
    let application = gpui::application().with_assets(gpui::assets::AllAssets);
    application.on_reopen(move |cx| {
        if !windows::has_viewer_windows(cx) {
            open_arguments(reopen_arguments.clone(), None, false, cx);
        }
    });
    application.run(move |cx| {
        gpui::init(cx);
        account_ui::init(cx);
        hosting_ui::init(cx);
        platform::install_scrollbar_preference(scrollbar_preference, cx);
        windows::init(cx);
        interface_state::init(cx);
        command_usage::init(cx);
        settings_service::init(cx);
        jaywalk::accounts::application::init(cx);
        recents::init(recent_store, cx);
        windows::apply_application_settings(&settings.application, cx);
        if let Err(error) = viewer::init(&arguments, &settings, cx) {
            eprintln!("Could not apply keymap: {error}");
            cx.quit();
            return;
        }
        appearance::init(&settings, cx);
        windows::listen(receiver, cx);
        if let Some(prepared) = initial
            && let Err(error) = windows::open(prepared, None, cx)
        {
            eprintln!("{error}");
            cx.quit();
        }
    });
    Ok(())
}

fn open_arguments(
    arguments: Arguments,
    origin: Option<WeakEntity<Viewer>>,
    require_repository: bool,
    cx: &mut App,
) {
    open_arguments_after(
        arguments,
        origin,
        require_repository,
        None,
        windows::OpenDisposition::Configured,
        cx,
    );
}
fn open_arguments_in_new_window(
    arguments: Arguments,
    origin: Option<WeakEntity<Viewer>>,
    require_repository: bool,
    cx: &mut App,
) {
    open_arguments_after(
        arguments,
        origin,
        require_repository,
        None,
        windows::OpenDisposition::NewWindow,
        cx,
    );
}
fn show_application_page(
    arguments: Arguments,
    command: jaywalk::commands::CommandId,
    cx: &mut App,
) {
    if let Some((handle, viewer)) = windows::preferred_viewer(cx) {
        cx.defer(move |cx| {
            if handle
                .update(cx, |_, window, cx| {
                    viewer.update(cx, |viewer, cx| viewer.execute_command(command, window, cx));
                    window.activate_window();
                    cx.activate(true);
                })
                .is_err()
            {
                show_application_page(arguments, command, cx);
            }
        });
    } else if matches!(
        command,
        jaywalk::commands::CommandId::Accounts | jaywalk::commands::CommandId::SelectKeybindings
    ) {
        cx.spawn(async move |cx| {
            let prepared = cx
                .background_spawn(async move {
                    let mut arguments = arguments.for_welcome();
                    arguments.normalize()?;
                    let settings = SettingsSource::resolve(arguments.config.as_deref())?.read()?;
                    Ok::<_, String>((arguments, settings))
                })
                .await;
            cx.update(|cx| match prepared {
                Ok((arguments, settings)) => {
                    if let Err(error) =
                        if command == jaywalk::commands::CommandId::SelectKeybindings {
                            preferences_window::show_keyboard(arguments, settings, cx)
                        } else {
                            preferences_window::show_accounts(arguments, settings, command, cx)
                        }
                    {
                        eprintln!("Could not open Accounts: {error}");
                    }
                }
                Err(error) => eprintln!("Could not open Accounts: {error}"),
            });
        })
        .detach();
    } else {
        open_arguments_after(
            arguments.for_welcome(),
            None,
            false,
            Some(command),
            windows::OpenDisposition::NewWindow,
            cx,
        );
    }
}

fn show_recent_repository_picker(arguments: Arguments, cx: &mut App) {
    open_arguments_after(
        arguments.for_welcome(),
        None,
        false,
        Some(jaywalk::commands::CommandId::OpenRecent),
        windows::OpenDisposition::Configured,
        cx,
    );
}
fn open_arguments_after(
    mut arguments: Arguments,
    origin: Option<WeakEntity<Viewer>>,
    require_repository: bool,
    after_open: Option<jaywalk::commands::CommandId>,
    disposition: windows::OpenDisposition,
    cx: &mut App,
) {
    let error_arguments = arguments.for_welcome();
    cx.spawn(async move |cx| {
        let result = cx
            .background_spawn(async move {
                arguments.normalize()?;
                if require_repository && arguments.welcome {
                    return Err("The selected folder is not a Git or Jujutsu repository.".into());
                }
                let settings = SettingsSource::resolve(arguments.config.as_deref())?.read()?;
                Ok::<_, String>(windows::PreparedWindow::load(arguments, settings))
            })
            .await;
        let result = match result {
            Ok(prepared) => cx.update(|cx| {
                let id = windows::open_with_disposition(
                    prepared,
                    None,
                    disposition,
                    origin.as_ref(),
                    cx,
                )?;
                if let Some(command) = after_open {
                    windows::dispatch_command(id, command, cx)?;
                }
                Ok(())
            }),
            Err(error) => Err(error),
        };
        if let Err(error) = result {
            cx.update(|cx| report_open_error(error_arguments, origin, error, cx));
        }
    })
    .detach();
}
fn report_open_error(
    arguments: Arguments,
    origin: Option<WeakEntity<Viewer>>,
    error: String,
    cx: &mut App,
) {
    if let Some(origin) = origin {
        let _ = origin.update(cx, |viewer, cx| viewer.report_open_error(error, cx));
        return;
    }
    let arguments = arguments.for_welcome();
    cx.spawn(async move |cx| {
        let config = arguments.config.clone();
        let requested = arguments.clone();
        let settings = cx
            .background_spawn(async move {
                let settings = SettingsSource::resolve(config.as_deref())?.read()?;
                Ok::<_, String>(windows::PreparedWindow::load(requested, settings))
            })
            .await;
        match settings {
            Ok(prepared) => cx.update(|cx| match windows::open(prepared, None, cx) {
                Ok(id) => windows::report_welcome_error(id, error, cx),
                Err(open_error) => {
                    eprintln!("{error}; could not show welcome: {open_error}")
                }
            }),
            Err(settings_error) => eprintln!("{error}; could not read settings: {settings_error}"),
        }
    })
    .detach();
}
// Keep File > Open Repository usable when the app stays open without windows.
fn choose_repository(arguments: Arguments, origin: Option<WeakEntity<Viewer>>, cx: &mut App) {
    choose_repository_with_disposition(arguments, origin, windows::OpenDisposition::Configured, cx);
}
fn choose_repository_in_new_window(
    arguments: Arguments,
    origin: Option<WeakEntity<Viewer>>,
    cx: &mut App,
) {
    choose_repository_with_disposition(arguments, origin, windows::OpenDisposition::NewWindow, cx);
}
fn choose_repository_with_disposition(
    arguments: Arguments,
    origin: Option<WeakEntity<Viewer>>,
    disposition: windows::OpenDisposition,
    cx: &mut App,
) {
    let receiver = cx.prompt_for_paths(PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some("Open repository".into()),
    });
    cx.spawn(async move |cx| match receiver.await {
        Ok(Ok(Some(paths))) => {
            if let Some(path) = paths.into_iter().next() {
                cx.update(|cx| {
                    open_arguments_after(
                        arguments.for_repository(path),
                        origin,
                        true,
                        None,
                        disposition,
                        cx,
                    )
                });
            }
        }
        Ok(Ok(None)) => {}
        result => {
            let error = format!("Could not select repository: {result:?}");
            cx.update(|cx| report_open_error(arguments, origin, error, cx));
        }
    })
    .detach();
}
fn choose_comparison(arguments: Arguments, origin: Option<WeakEntity<Viewer>>, cx: &mut App) {
    let receiver = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: true,
        multiple: true,
        prompt: Some("Choose two files or two folders to compare".into()),
    });
    cx.spawn(async move |cx| match receiver.await {
        Ok(Ok(Some(paths))) if paths.len() == 2 => {
            let mut arguments = arguments.for_repository(arguments.directory().to_owned());
            arguments.diff = Some(paths);
            cx.update(|cx| open_arguments(arguments, origin, false, cx));
        }
        Ok(Ok(None)) => {}
        result => {
            let error = match result {
                Ok(Ok(Some(_))) => "Select exactly two files or two folders to compare.".into(),
                other => format!("Could not select comparison inputs: {other:?}"),
            };
            cx.update(|cx| report_open_error(arguments, origin, error, cx));
        }
    })
    .detach();
}
