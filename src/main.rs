mod access;
mod app;
mod chunk;
mod installed;
mod instance;
mod lifecycle;
mod menu;
mod permissions;
mod platform;
mod routes;
mod translate;
mod update;
mod voice;

use std::{env, fs, path::PathBuf, process::ExitCode};

fn engine() -> PathBuf {
    env::current_exe()
        .expect("Missing executable")
        .parent()
        .unwrap()
        .join("../Resources/Engine")
}

fn smoke() -> Option<()> {
    let run =
        |text: &str, lang: &str| translate::run(translate::next(), &engine(), text, lang, true);
    let chinese = run("Commit the transaction.", "Chinese")?;
    let english = run(&chinese, "English")?;
    let french = run("Please open https://example.org.", "French")?;
    println!("{chinese}\n{english}\n{french}");
    (menu::languages().count() == 102
        && chinese.chars().any(|c| ('一'..='鿿').contains(&c))
        && english.to_lowercase().contains("transaction")
        && french.contains("https://example.org")
        && french.to_lowercase().contains("ouvr"))
    .then_some(())
}

fn document(path: String) -> Option<()> {
    let content = fs::read_to_string(path).ok()?;
    let text = (7001..=7005)
        .map(|n| format!("Report number {n}. {}", content.trim()))
        .collect::<Vec<_>>()
        .join("\n\n");
    for context in [true, false] {
        let result = translate::run(translate::next(), &engine(), &text, "Chinese", context)?;
        if !(7001..=7005).all(|n| result.matches(&n.to_string()).count() == 1) {
            return None;
        }
        println!(
            "Document translated: {} bytes, context = {context}, {} characters",
            text.len(),
            result.chars().count()
        );
    }
    Some(())
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let result = match args.next().as_deref() {
        Some("--test-menu") => menu::check().then_some(()),
        Some("--self-test") => smoke(),
        Some("--test-document") => args.next().and_then(document),
        _ => {
            let Some(directory) = lifecycle::support_directory() else {
                return ExitCode::FAILURE;
            };
            let _owner = match instance::acquire(&directory) {
                Ok(Some(owner)) => owner,
                Ok(None) => return ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("Cannot acquire the PP instance lock: {error}");
                    return ExitCode::FAILURE;
                }
            };
            update::dictionaries::initialize(&directory);
            update::model::initialize(directory);
            platform::run();
            Some(())
        }
    };
    if result.is_some() {
        ExitCode::SUCCESS
    } else {
        eprintln!("PP integration check failed");
        ExitCode::FAILURE
    }
}
