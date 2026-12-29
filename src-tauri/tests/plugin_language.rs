use rustrunner_lib::plugins::language::{
    build_plan, load_spec, plugin_languages, toolchain_status, validate_spec, PluginLanguageSpec,
};
use rustrunner_lib::plugins::{PluginInfo, PluginManifest};

fn manifest(languages: Vec<String>) -> PluginManifest {
    PluginManifest {
        id: "crystal-support".into(),
        name: "Crystal".into(),
        version: "1.0.0".into(),
        description: String::new(),
        languages,
        tools: vec!["crystal".into()],
        permissions: vec!["language".into(), "tool".into()],
        requires: Vec::new(),
    }
}

fn spec() -> PluginLanguageSpec {
    PluginLanguageSpec {
        id: "crystal".into(),
        name: "Crystal".into(),
        extension: "cr".into(),
        tool: "crystal".into(),
        tool_candidates: vec!["crystal".into()],
        version_args: vec!["--version".into()],
        compile_args: vec!["build".into()],
        run_args: Vec::new(),
        needs_compile: true,
    }
}

fn install(dir: &std::path::Path, languages: Vec<String>) -> PluginInfo {
    let plugin_dir = dir.join("crystal-support");
    std::fs::create_dir_all(&plugin_dir).expect("mkdir");
    std::fs::write(
        plugin_dir.join("languages.json"),
        serde_json::to_string(&vec![spec()]).expect("json"),
    )
    .expect("write");
    PluginInfo {
        manifest: manifest(languages),
        path: plugin_dir.join("plugin.json").to_string_lossy().to_string(),
        enabled: true,
        errors: Vec::new(),
    }
}

#[test]
fn plugin_language_is_registered_only_when_declared() {
    let dir = tempfile::tempdir().expect("tempdir");
    let declared = install(dir.path(), vec!["crystal".into()]);
    let languages = plugin_languages(&[declared]);
    assert_eq!(languages.len(), 1);
    assert_eq!(languages[0].id, "crystal");
    assert_eq!(languages[0].plugin_id, "crystal-support");

    let undeclared = install(dir.path(), Vec::new());
    assert!(plugin_languages(&[undeclared]).is_empty());
}

#[test]
fn disabled_plugin_language_is_ignored() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut plugin = install(dir.path(), vec!["crystal".into()]);
    plugin.enabled = false;
    assert!(plugin_languages(&[plugin]).is_empty());
}

#[test]
fn plugin_language_builds_a_compile_plan() {
    let dir = tempfile::tempdir().expect("tempdir");
    let plugin = install(dir.path(), vec!["crystal".into()]);
    let languages = plugin_languages(&[plugin]);
    let source = dir.path().join("main.cr");
    std::fs::write(&source, "puts 1").expect("write");
    let plan = build_plan(&languages[0], &source, dir.path()).expect("plan");
    assert_eq!(plan.program, "crystal");
    assert!(plan.args.contains(&"build".to_string()));
    assert!(plan.output_path.is_some());
}

#[test]
fn missing_tool_reports_unavailable_without_panicking() {
    let dir = tempfile::tempdir().expect("tempdir");
    let plugin = install(dir.path(), vec!["crystal".into()]);
    let languages = plugin_languages(&[plugin]);
    let status = toolchain_status(&languages[0], &std::collections::HashMap::new());
    assert_eq!(status.language, "crystal");
    if !status.available {
        assert!(status.message.is_some());
    }
}

#[test]
fn rejects_language_that_collides_with_builtin() {
    let mut s = spec();
    s.id = "python".into();
    assert!(validate_spec(&s).is_err());
}

#[test]
fn loads_specs_from_disk() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("languages.json"),
        serde_json::to_string(&vec![spec()]).expect("json"),
    )
    .expect("write");
    let specs = load_spec(dir.path()).expect("load");
    assert_eq!(specs.len(), 1);
    assert!(validate_spec(&specs[0]).is_ok());
}
