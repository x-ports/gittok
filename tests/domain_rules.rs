use gittok::credential::protocol::parse_request;
use gittok::domain::config::Config;
use gittok::domain::date::{parse_date, validate_expiry};
use gittok::domain::naming::{
    clean_host, normalize_host, normalize_org, normalize_repo_pattern, normalize_token_name,
    normalize_username, validate_org, validate_repo_pattern, validate_token_name,
};
use gittok::domain::routing::pattern::pattern_specificity;
use gittok::domain::routing::{Selection, find_conflicts, select, target_from_host_path};
use gittok::domain::token::{Backend, TokenEntry};

fn entry(org: &str, repos: &[&str], enabled: bool) -> TokenEntry {
    TokenEntry {
        host: "github.com".to_string(),
        org: org.to_string(),
        username: "x-access-token".to_string(),
        backend: Backend::File,
        enabled,
        repos: repos.iter().map(|repo| repo.to_string()).collect(),
        expires: None,
        note: None,
    }
}

fn config_with(tokens: &[(&str, TokenEntry)]) -> Config {
    let mut config = Config::new("testbox");
    for (name, token) in tokens {
        config.tokens.insert(name.to_string(), token.clone());
    }
    config
}

#[test]
fn normalizes_and_validates_names() {
    assert_eq!(normalize_host(" GitHub.com:443 "), "github.com");
    assert_eq!(clean_host("GitHub.com:443").unwrap(), "github.com");
    assert!(clean_host("https://github.com").is_err());
    assert!(clean_host("ghe.example.com:8443").is_ok());

    assert_eq!(normalize_org(" My-Org ").unwrap(), "my-org");
    assert!(validate_org("my-org").is_ok());
    assert!(validate_org("My-Org").is_err());
    assert!(validate_org("-bad").is_err());
    assert!(normalize_org("bad/org").is_err());

    assert_eq!(normalize_token_name("OrgA-CI").unwrap(), "orga-ci");
    assert_eq!(normalize_token_name("ci.run_1").unwrap(), "ci.run_1");
    assert!(validate_token_name("BadName").is_err());
    assert!(normalize_token_name("bad name").is_err());
    assert!(normalize_token_name("").is_err());

    assert_eq!(normalize_repo_pattern(" Infra-* ").unwrap(), "infra-*");
    assert!(validate_repo_pattern("*").is_ok());
    assert!(validate_repo_pattern("a**").is_err());
    assert!(validate_repo_pattern("a/b").is_err());
    assert!(validate_repo_pattern("a?b").is_err());

    assert_eq!(
        normalize_username(" x-access-token ").unwrap(),
        "x-access-token"
    );
    assert!(normalize_username("   ").is_err());
    assert!(normalize_username("bad user").is_err());
}

#[test]
fn parses_and_validates_dates() {
    let today = parse_date("2026-12-16").unwrap();
    assert!(validate_expiry("2026-12-16", today).is_ok());
    assert!(validate_expiry("2026-12-17", today).is_ok());
    assert!(validate_expiry("2026-12-15", today).is_err());
    assert!(parse_date("2026-02-30").is_err());
    assert!(parse_date("16-12-2026").is_err());
    assert!(parse_date("2026-2-3").is_err());
}

#[test]
fn validates_config_model() {
    assert!(Config::new("testbox").validate().is_ok());
    assert!(Config::new("  ").validate().is_err());

    let mut bad_name = Config::new("testbox");
    bad_name
        .tokens
        .insert("BadName".into(), entry("orga", &[], true));
    assert!(bad_name.validate().is_err());

    let mut bad_org = Config::new("testbox");
    bad_org
        .tokens
        .insert("orga".into(), entry("Orga", &[], true));
    assert!(bad_org.validate().is_err());

    let mut bad_pattern = Config::new("testbox");
    bad_pattern
        .tokens
        .insert("orga".into(), entry("orga", &["a/b"], true));
    assert!(bad_pattern.validate().is_err());

    let mut bad_expiry = Config::new("testbox");
    let mut token = entry("orga", &[], true);
    token.expires = Some("2026-13-01".into());
    bad_expiry.tokens.insert("orga".into(), token);
    assert!(bad_expiry.validate().is_err());

    let mut old_version = Config::new("testbox");
    old_version.version = 1;
    assert!(old_version.validate().is_err());

    let unknown_field = "version = 2\nmachine = \"x\"\nextra = true\n[tokens]\n";
    assert!(toml::from_str::<Config>(unknown_field).is_err());
}

#[test]
fn scores_patterns_and_extracts_targets() {
    assert_eq!(pattern_specificity("*", None), Some(0));
    assert_eq!(pattern_specificity("*", Some("anything")), Some(0));
    assert_eq!(pattern_specificity("app", None), None);
    assert_eq!(pattern_specificity("app", Some("other")), None);
    let exact = pattern_specificity("app", Some("app")).unwrap();
    let wildcard = pattern_specificity("app-*", Some("app-api")).unwrap();
    assert!(
        exact > wildcard,
        "exact {exact} should beat wildcard {wildcard}"
    );
    assert_eq!(pattern_specificity("infra-*", Some("infra")), None);
    assert!(pattern_specificity("infra-*", Some("infra-db")).is_some());
    assert!(pattern_specificity("a*b*c", Some("axxbyyc")).is_some());
    assert!(pattern_specificity("a*b*c", Some("axxbyycp")).is_none());
    assert_eq!(
        pattern_specificity("a*", Some("ab")),
        pattern_specificity("*b", Some("ab"))
    );

    let target = target_from_host_path("GitHub.com", "/Acme/Infra-Repo.git").unwrap();
    assert_eq!(target.host, "github.com");
    assert_eq!(target.org, "acme");
    assert_eq!(target.repo.as_deref(), Some("infra-repo"));

    let org_only = target_from_host_path("github.com", "acme").unwrap();
    assert_eq!(org_only.repo, None);
    assert!(target_from_host_path("bad host", "acme/repo.git").is_none());
    assert!(target_from_host_path("github.com", "acme/bad repo.git").is_none());
    assert!(target_from_host_path("github.com", "acme/repo/extra.git").is_none());
}

#[test]
fn selects_most_specific_token_and_reports_ambiguity() {
    let base = config_with(&[
        ("acme-all", entry("acme", &[], true)),
        ("acme-infra", entry("acme", &["infra-*"], true)),
        ("acme-deploy", entry("acme", &["deploy-prod"], true)),
        ("beta", entry("beta", &[], true)),
    ]);

    let name_for = |config: &Config, path: &str| {
        let target = target_from_host_path("github.com", path).unwrap();
        match select(config, &target) {
            Selection::Single { name, .. } => Some(name.to_string()),
            Selection::Ambiguous { names } => Some(format!("ambiguous:{}", names.join(","))),
            Selection::None => None,
        }
    };

    assert_eq!(
        name_for(&base, "acme/deploy-prod.git").as_deref(),
        Some("acme-deploy")
    );
    assert_eq!(
        name_for(&base, "acme/infra-db.git").as_deref(),
        Some("acme-infra")
    );
    assert_eq!(name_for(&base, "acme/app.git").as_deref(), Some("acme-all"));
    assert_eq!(name_for(&base, "acme").as_deref(), Some("acme-all"));
    assert_eq!(
        name_for(&base, "beta/anything.git").as_deref(),
        Some("beta")
    );
    assert_eq!(name_for(&base, "unknown/anything.git"), None);

    let mut ambiguous = base.clone();
    ambiguous
        .tokens
        .insert("acme-infra2".into(), entry("acme", &["infra-*"], true));
    assert_eq!(
        name_for(&ambiguous, "acme/infra-db.git").as_deref(),
        Some("ambiguous:acme-infra,acme-infra2")
    );
    assert_eq!(
        name_for(&ambiguous, "acme/app.git").as_deref(),
        Some("acme-all")
    );

    let mut disabled_specific = base.clone();
    disabled_specific
        .tokens
        .get_mut("acme-infra")
        .unwrap()
        .enabled = false;
    assert_eq!(
        name_for(&disabled_specific, "acme/infra-db.git").as_deref(),
        Some("acme-infra")
    );

    let mut star = Config::new("testbox");
    star.tokens
        .insert("only".into(), entry("acme", &["*"], true));
    assert_eq!(
        name_for(&star, "acme/whatever.git").as_deref(),
        Some("only")
    );
    assert_eq!(name_for(&star, "acme").as_deref(), Some("only"));
}

#[test]
fn finds_static_conflicts() {
    let double_catch_all = config_with(&[
        ("one", entry("acme", &[], true)),
        ("two", entry("acme", &["*"], true)),
    ]);
    let conflicts = find_conflicts(&double_catch_all);
    assert_eq!(conflicts.len(), 1);
    assert!(conflicts[0].reason.contains("every repository"));

    let catch_all_and_specific = config_with(&[
        ("one", entry("acme", &[], true)),
        ("two", entry("acme", &["app-*"], true)),
    ]);
    assert!(find_conflicts(&catch_all_and_specific).is_empty());

    let duplicate_pattern = config_with(&[
        ("one", entry("acme", &["app-*"], true)),
        ("two", entry("acme", &["app-*"], true)),
    ]);
    let conflicts = find_conflicts(&duplicate_pattern);
    assert_eq!(conflicts.len(), 1);
    assert!(conflicts[0].reason.contains("app-*"));

    let different_patterns = config_with(&[
        ("one", entry("acme", &["app-*"], true)),
        ("two", entry("acme", &["infra-*"], true)),
    ]);
    assert!(find_conflicts(&different_patterns).is_empty());
}

#[test]
fn parses_credential_protocol_requests() {
    let request =
        parse_request("protocol=https\nhost=github.com\npath=acme/repo.git\n\nignored=1\n");
    assert_eq!(request.protocol(), Some("https".to_string()));
    let target = request.target().unwrap();
    assert_eq!(target.label(), "github.com/acme/repo");

    let via_url = parse_request("url=https://github.com:443/Acme/Infra-Repo.git\n\n");
    assert_eq!(via_url.protocol(), Some("https".to_string()));
    let target = via_url.target().unwrap();
    assert_eq!(target.host, "github.com");
    assert_eq!(target.org, "acme");
    assert_eq!(target.repo.as_deref(), Some("infra-repo"));

    let http = parse_request("protocol=http\nhost=github.com\npath=acme/repo.git\n\n");
    assert_eq!(http.protocol(), Some("http".to_string()));
    assert!(parse_request("host=github.com\n\n").target().is_none());
}
