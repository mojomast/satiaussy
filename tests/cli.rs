use assert_cmd::Command;
use predicates::str::contains;

#[test]
fn help_mentions_sensory_planning() {
    let mut cmd = Command::cargo_bin("satia").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(contains("Sensory-specific satiety"))
        .stdout(contains("analyze"));
}

#[test]
fn sample_outputs_variety_loop_report() {
    let mut cmd = Command::cargo_bin("satia").unwrap();
    cmd.arg("sample");
    cmd.assert()
        .success()
        .stdout(contains("Satia sensory satisfaction map"))
        .stdout(contains("Variety-loop/grazing risk"))
        .stdout(contains("Snack shelf layout"));
}

#[test]
fn analyze_leftovers_outputs_monotony_refresh() {
    let mut cmd = Command::cargo_bin("satia").unwrap();
    cmd.args([
        "analyze",
        "--title",
        "day three lunch",
        "--context",
        "leftovers",
        "--item",
        "label=pasta,flavor=savory,texture=soft,temp=warm,novelty=2,visibility=4,friction=5",
        "--item",
        "label=sauce,flavor=savory,texture=soft,temp=warm,novelty=2,visibility=4,friction=5",
        "--boredom",
        "9",
    ]);
    cmd.assert()
        .success()
        .stdout(contains("Monotony risk"))
        .stdout(contains("Leftover refresh"));
}

#[test]
fn analyze_json_contains_scores() {
    let mut cmd = Command::cargo_bin("satia").unwrap();
    cmd.args([
        "analyze",
        "--json",
        "--context",
        "snack_shelf",
        "--item",
        "label=chips,flavor=savory,texture=crunchy,temp=room,novelty=9,visibility=9,friction=1",
        "--item",
        "label=candy,flavor=sweet,texture=chewy,temp=room,novelty=9,visibility=9,friction=1",
        "--item",
        "label=salsa,flavor=sour,texture=juicy,temp=cold,novelty=8,visibility=8,friction=2",
    ]);
    cmd.assert()
        .success()
        .stdout(contains("\"variety_loop_score\""))
        .stdout(contains("\"item_scores\""));
}

#[test]
fn safety_flag_suppresses_optimization_language() {
    let mut cmd = Command::cargo_bin("satia").unwrap();
    cmd.args([
        "analyze",
        "--context",
        "meal",
        "--safety",
        "allergy",
        "--item",
        "label=soup,flavor=savory,texture=soft,temp=warm",
    ]);
    cmd.assert()
        .success()
        .stdout(contains("Safety boundary"))
        .stdout(contains("professional guidance"));
}
