use pretty_assertions::assert_eq;
use zenith_bar::config::resolve;
use zenith_bar::modules::ModuleId;

#[test]
fn runners_are_off_until_they_are_in_the_layout() {
    let config = resolve("").expect("defaults are valid");

    assert!(!config.layout.contains(ModuleId::Runners));
    assert_eq!(config.runners.repos, Vec::<String>::new());
    assert_eq!(config.runners.interval, 30);
    assert_eq!(config.runners.token_command, "gh auth token");
    assert_eq!(config.runners.api_url, "https://api.github.com");
}

#[test]
fn every_runners_key_can_be_set() {
    let text = r#"
[layout]
left = ["clipboard", "runners"]

[runners]
repos = ["CPT-Dawn/PeekaBus", "acme/web.site"]
expected = 7
interval = 60
token_command = "pass github/token"
api_url = "https://ghe.example.com/api/v3"
on_right_click = ""
"#;
    let config = resolve(text).expect("valid config");

    assert_eq!(
        config.layout.left,
        vec![ModuleId::Clipboard, ModuleId::Runners]
    );
    assert_eq!(config.runners.repos, ["CPT-Dawn/PeekaBus", "acme/web.site"]);
    assert_eq!(config.runners.expected, 7);
    assert_eq!(config.runners.interval, 60);
    assert_eq!(config.runners.token_command, "pass github/token");
    assert_eq!(config.runners.api_url, "https://ghe.example.com/api/v3");
    assert_eq!(config.runners.actions.on_right_click.as_deref(), Some(""));
}

fn messages(text: &str) -> Vec<String> {
    resolve(text)
        .expect_err("invalid config")
        .into_iter()
        .map(|d| d.message)
        .collect()
}

#[test]
fn a_repo_must_be_owner_slash_name() {
    assert_eq!(
        messages("[runners]\nrepos = [\"PeekaBus\"]\n"),
        ["`PeekaBus` is not a repository; write it as \"owner/name\""]
    );
}

#[test]
fn polling_faster_than_every_ten_seconds_is_refused() {
    assert_eq!(
        messages("[runners]\ninterval = 5\n"),
        ["interval must be at least 10 seconds"]
    );
}

#[test]
fn the_token_command_and_api_url_must_be_usable() {
    assert_eq!(
        messages("[runners]\ntoken_command = \" \"\napi_url = \"api.github.com\"\n"),
        [
            "token_command must not be empty",
            "api_url must start with https:// or http://",
        ]
    );
}

#[test]
fn runners_carry_no_deprecation_warnings() {
    let config = resolve("[layout]\nleft = [\"runners\"]\n\n[runners]\nexpected = 1\n")
        .expect("valid config");

    assert_eq!(config.layout.left, vec![ModuleId::Runners]);
    assert_eq!(config.runners.expected, 1);
    assert_eq!(config.warnings, Vec::new());
}

fn warnings(text: &str) -> Vec<(usize, usize, String)> {
    resolve(text)
        .expect("a leftover cockpit still loads")
        .warnings
        .into_iter()
        .map(|d| (d.line, d.column, d.message))
        .collect()
}

#[test]
fn a_leftover_cockpit_table_is_ignored_with_a_warning() {
    let text = r#"
[cockpit]
repos = ["acme/web"]
interval = "soon"

[[cockpit.feeds]]
command = "my-feed"
"#;

    assert_eq!(resolve(text).unwrap().runners.repos, Vec::<String>::new());
    assert_eq!(
        warnings(text),
        [(
            2,
            2,
            "[cockpit] was removed in 2.6.0 and is ignored; runner keys go in [runners]"
                .to_string()
        )]
    );
}

#[test]
fn a_leftover_cockpit_module_is_dropped_from_the_layout_with_a_warning() {
    let text = "[layout]\nleft = [\"clock\", \"cockpit\"]\n";

    assert_eq!(resolve(text).unwrap().layout.left, vec![ModuleId::Clock]);
    assert_eq!(
        warnings(text),
        [(
            2,
            18,
            "module `cockpit` was removed in 2.6.0 and is ignored; use `runners` for the runner fleet"
                .to_string()
        )]
    );
}
