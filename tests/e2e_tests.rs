use std::process::Command;
use std::str;

fn run_optimizer(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_toll-optimizer"))
        .args(args)
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Command failed with status: {:?}\nStderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).to_string()
}

fn run_optimizer_fail(args: &[&str]) -> (String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_toll-optimizer"))
        .args(args)
        .output()
        .expect("Failed to execute command");

    assert!(
        !output.status.success(),
        "Command should have failed but succeeded\nStdout: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    (
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

fn run_optimizer_with_stderr(args: &[&str]) -> (String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_toll-optimizer"))
        .args(args)
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Command failed with status: {:?}\nStderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    (
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

#[test]
fn test_e2e_light_vehicles() {
    let output = run_optimizer(&["tests/csv/2025-08-28 - light vehicles.csv"]);

    assert!(output.contains("--- Processing Summary ---"));
    assert!(output.contains("Trips Processed: 62"));
    assert!(output.contains("Trips Skipped:   0"));
    assert!(output.contains("Total Bill Cost: $438.35"));
    assert!(output.contains("--- Time-Based Analysis ---"));
    assert!(output.contains("--- Distance-Based Analysis ---"));
}

#[test]
fn test_e2e_invalid_entry() {
    let output = run_optimizer(&["tests/csv/2026-02-28 - invalid entry.csv"]);

    assert!(output.contains("--- Processing Summary ---"));
    assert!(output.contains("Trips Processed: 6"));
    assert!(output.contains("Trips Skipped:   3"));
    assert!(output.contains("Unrecognized Access Points:"));
    assert!(output.contains("- Doober | NOT RECOGNIZED"));
    assert!(output.contains("- Goober | NOT RECOGNIZED"));
    assert!(output.contains("Unrecognized Vehicle Classes:"));
    assert!(output.contains("- Space Shuttle | NOT RECOGNIZED"));
}

#[test]
fn test_e2e_mixed_case() {
    let output = run_optimizer(&["tests/csv/2026-04-28 - mixed case.csv"]);

    assert!(output.contains("--- Processing Summary ---"));
    assert!(output.contains("Trips Processed: 17"));
    assert!(output.contains("Trips Skipped:   0"));
    assert!(output.contains("Total Bill Cost: $389.23"));
}

#[test]
fn test_e2e_no_preamble() {
    let output = run_optimizer(&["tests/csv/2026-02-28 - no preamble.csv"]);

    assert!(output.contains("--- Processing Summary ---"));
    assert!(output.contains("Trips Processed: 8"));
    assert!(output.contains("Trips Skipped:   0"));
}

#[test]
fn test_e2e_json_output() {
    let output = run_optimizer(&["tests/csv/2026-02-28 - invalid entry.csv", "--json"]);

    let json: serde_json::Value =
        serde_json::from_str(&output).expect("Output should be valid JSON");
    assert_eq!(json["summary"]["total_processed"], 6);
    assert_eq!(json["summary"]["total_skipped"], 3);
    assert!(
        json["summary"]["unknown_points"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("Goober"))
    );
    assert!(
        json["summary"]["unknown_points"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("Doober"))
    );
    assert!(
        json["summary"]["unknown_vehicle_classes"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("Space Shuttle"))
    );
}

#[test]
fn test_e2e_markdown_output() {
    let output = run_optimizer(&["tests/csv/2026-02-28 - invalid entry.csv", "--markdown"]);

    assert!(output.contains("# Toll Optimizer Analysis Report"));
    assert!(output.contains("## Processing Summary"));
    assert!(output.contains("| Trips Processed | 6 |"));
    assert!(output.contains("| Trips Skipped | 3 |"));
    assert!(output.contains("### Unrecognized Vehicle Classes"));
    assert!(output.contains("- Space Shuttle | NOT RECOGNIZED"));
}

#[test]
fn test_e2e_single_trip() {
    let output = run_optimizer(&[
        "--entry",
        "McCowan",
        "--exit",
        "Hwy404",
        "--date",
        "2026-05-12",
        "--time",
        "08:00 AM",
    ]);

    assert!(output.contains("--- Single Trip Cost Analysis ---"));
    assert!(output.contains("Route: McCowan -> Hwy404"));
    assert!(output.contains("Base Toll: $4.52"));
    assert!(output.contains("Trip Charge: $1.00"));
    assert!(output.contains("Total Estimated Cost: $5.52"));
}

#[test]
fn test_e2e_single_trip_json() {
    let output = run_optimizer(&[
        "--entry",
        "McCowan",
        "--exit",
        "Hwy404",
        "--date",
        "2026-05-12",
        "--time",
        "08:00 AM",
        "--json",
    ]);

    let json: serde_json::Value =
        serde_json::from_str(&output).expect("Output should be valid JSON");
    assert_eq!(json["entry"], "McCowan");
    assert_eq!(json["exit"], "Hwy404");

    let base_toll = json["base_toll"].as_f64().unwrap();
    assert!((base_toll - 4.52).abs() < 0.01);
    assert_eq!(json["trip_charge"], 1.0);
    assert_eq!(json["total_estimated_cost"], base_toll + 1.0);
}

#[test]
fn test_e2e_camera_charges() {
    let output = run_optimizer(&["tests/csv/2025-08-28 - camera charges.csv"]);

    assert!(output.contains("Camera Charges by Transponder/Plate:"));
    assert!(output.contains("  - A12345K0: $15.90"));
    assert!(output.contains("  - A12345K1: $37.10"));

    // A12345K2 has $0.00, so it should NOT be in the camera charges list
    // We check for the specific list item format to avoid matching other sections
    assert!(!output.contains("  - A12345K2:"));

    assert!(output.contains("Tip: Leasing a transponder for $31.50 (plus applicable taxes) per year will save you money on the camera charges."));
}

#[test]
fn test_e2e_fail_missing_file() {
    let (_, stderr) = run_optimizer_fail(&["non_existent_file.csv"]);
    assert!(stderr.contains("File 'non_existent_file.csv' not found."));
}

#[test]
fn test_e2e_fail_invalid_date() {
    let (_, stderr) = run_optimizer_fail(&["--current-price", "--date", "2026-13-01"]);
    assert!(stderr.contains("Invalid date format"));
}

#[test]
fn test_e2e_fail_invalid_time() {
    let (_, stderr) = run_optimizer_fail(&["--current-price", "--time", "25:00"]);
    assert!(stderr.contains("Invalid time format"));
}

#[test]
fn test_e2e_fail_invalid_vehicle_class() {
    let (_, stderr) = run_optimizer_fail(&["--current-price", "--vehicle-class", "Unicycle"]);
    assert!(stderr.contains("Invalid vehicle class"));
}

#[test]
fn test_e2e_fail_invalid_access_point() {
    let (_, stderr) = run_optimizer_fail(&["--entry", "Nowhere", "--exit", "Hwy404"]);
    assert!(stderr.contains("Invalid entry point"));
}

#[test]
fn test_e2e_list_timeslots() {
    let output = run_optimizer(&["--list-timeslots"]);

    assert!(output.contains("407 ETR Pricing Timeslots:"));
    assert!(!output.contains("2026+"));
    assert!(!output.contains("2025"));
    assert!(output.contains("5:00 AM"));
    assert!(output.contains("12:30 PM"));

    // Explicit 2026 date should list 2026 timeslots (no 12:30 PM slot)
    let output_2026 = run_optimizer(&["--list-timeslots", "--date", "2026-05-12"]);
    assert!(output_2026.contains("5:00 AM"));
    assert!(!output_2026.contains("12:30 PM"));
}

#[test]
fn test_e2e_list_timeslots_json() {
    let output = run_optimizer(&["--list-timeslots", "--json"]);
    let json: serde_json::Value =
        serde_json::from_str(&output).expect("Output should be valid JSON");
    assert!(json["weekday"].is_array());
    assert!(json["weekend_holiday"].is_array());
    assert!(
        json["weekday"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("5:00 AM"))
    );
}

#[test]
fn test_e2e_list_timeslots_markdown() {
    let output = run_optimizer(&["--list-timeslots", "--markdown"]);
    assert!(output.contains("# 407 ETR Pricing Timeslots"));
    assert!(output.contains("## Weekday"));
    assert!(output.contains("- 5:00 AM"));
}

#[test]
fn test_e2e_list_access_points_json() {
    let output = run_optimizer(&["--list-access-points", "--json"]);
    let json: serde_json::Value =
        serde_json::from_str(&output).expect("Output should be valid JSON");
    assert!(json.is_array());
    assert!(json.as_array().unwrap().contains(&serde_json::json!("QEW")));
}

#[test]
fn test_e2e_list_access_points_markdown() {
    let output = run_optimizer(&["--list-access-points", "--markdown"]);
    assert!(output.contains("# Recognized 407 ETR Access Points"));
    assert!(output.contains("- QEW"));
}

#[test]
fn test_e2e_show_summary_text() {
    let output = run_optimizer(&[
        "tests/csv/2025-08-28 - light vehicles.csv",
        "--show-summary",
    ]);

    assert!(output.contains("--- Processing Summary ---"));
    assert!(output.contains("Trips Processed: 62"));
    assert!(output.contains("--- Time-Based Analysis ---"));
    assert!(output.contains("--- Distance-Based Analysis ---"));

    // Check that individual trips are NOT present
    // Individual trips follow the pattern: "      - Date Time (Entry -> Exit: Distancekm) [Type] [$Cost]"
    assert!(!output.contains("      - 22 Jul 25 5:25 PM"));
    assert!(!output.contains("      - 31 Jul 25 6:26 PM"));
}

#[test]
fn test_e2e_show_summary_json() {
    let output = run_optimizer(&[
        "tests/csv/2025-08-28 - light vehicles.csv",
        "--json",
        "--show-summary",
    ]);

    let json: serde_json::Value =
        serde_json::from_str(&output).expect("Output should be valid JSON");

    assert_eq!(json["summary"]["total_processed"], 62);

    // Verify "trips" key is recursively removed
    fn check_no_trips(value: &serde_json::Value) {
        match value {
            serde_json::Value::Object(obj) => {
                assert!(!obj.contains_key("trips"));
                for v in obj.values() {
                    check_no_trips(v);
                }
            }
            serde_json::Value::Array(arr) => {
                for v in arr {
                    check_no_trips(v);
                }
            }
            _ => {}
        }
    }

    check_no_trips(&json);
}

#[test]
fn test_e2e_show_summary_markdown() {
    let output = run_optimizer(&[
        "tests/csv/2025-08-28 - light vehicles.csv",
        "--markdown",
        "--show-summary",
    ]);

    assert!(output.contains("# Toll Optimizer Analysis Report"));
    assert!(output.contains("## Processing Summary"));

    // Markdown trip tables have specific headers
    assert!(!output.contains("| Date | Time | Route | Distance | Type | Cost | Optimization |"));
    assert!(!output.contains("| Date | Time | Route | Distance | Type | Cost | Note |"));

    // Check for some summary data to ensure it's still there
    assert!(output.contains("## Time-Based Analysis"));
    assert!(output.contains("## Distance-Based Analysis"));
}

#[test]
fn test_e2e_stale_rate_warning() {
    let (_, stderr_2027) = run_optimizer_with_stderr(&["--current-price", "--date", "2027-05-12"]);
    assert!(
        stderr_2027.is_empty(),
        "2027 dates should not emit a stale-rate warning once 2027 tables are embedded"
    );

    let (stdout, stderr) = run_optimizer_with_stderr(&["--current-price", "--date", "2028-05-12"]);
    assert!(stdout.contains("--- Pricing Analysis for 2028-05-12"));
    assert!(stderr.contains("Warning: embedded 407 ETR rate tables only cover up to 2027."));
    assert!(stderr.contains("Pricing for 2028 reuses 2027 rates and may be outdated"));
}

#[test]
fn test_e2e_compare_years_flag_text_json_markdown() {
    // Without flag: should not show yearly comparison lines
    let baseline = run_optimizer(&["tests/csv/2026-04-28 - mixed case.csv"]);
    assert!(!baseline.contains("Total Bill Cost (2025 Rates):"));
    assert!(!baseline.contains("Total Bill Cost (2027 Rates):"));

    // 2026 bill with --compare-years (text) -> shows 2025 and 2027, omits 2026
    let text_2026 = run_optimizer(&["tests/csv/2026-04-28 - mixed case.csv", "--compare-years"]);
    assert!(text_2026.contains("Total Bill Cost: $389.23"));
    assert!(text_2026.contains("Total Bill Cost (2025 Rates): $"));
    assert!(!text_2026.contains("Total Bill Cost (2026 Rates): $"));
    assert!(text_2026.contains("Total Bill Cost (2027 Rates): $"));

    // 2025 bill with --compare-years (text) -> shows 2026 and 2027, omits 2025
    let text_2025 = run_optimizer(&[
        "tests/csv/2025-08-28 - light vehicles.csv",
        "--compare-years",
    ]);
    assert!(text_2025.contains("Total Bill Cost: $438.35"));
    assert!(!text_2025.contains("Total Bill Cost (2025 Rates): $"));
    assert!(text_2025.contains("Total Bill Cost (2026 Rates): $"));
    assert!(text_2025.contains("Total Bill Cost (2027 Rates): $"));

    // 2027 synthetic bill with --compare-years (text) -> shows 2025 and 2026, omits 2027
    let mut temp_2027 = tempfile::NamedTempFile::new().expect("create temp csv");
    use std::io::Write;
    writeln!(
        temp_2027,
        "\"Transponder/Plate Number\",\"Vehicle Class\",\"Date of Trip\",\"Entry Time\",\"Entry Point\",\"Exit Point\",\"Distance (km)\",\"Toll Charge ($)\",\"Trip Toll Charge ($)\",\"Camera Charge ($)\""
    )
    .unwrap();
    writeln!(
        temp_2027,
        "\"A12345K1\",\"Light vehicle\",\"12 May 27\",\"8:00 AM\",\"McCowan\",\"Hwy404\",\"7.252\",\"5.42\",\"1.00\",\"0.00\""
    )
    .unwrap();
    let text_2027 = run_optimizer(&[temp_2027.path().to_str().unwrap(), "--compare-years"]);
    assert!(text_2027.contains("Total Bill Cost (2025 Rates): $"));
    assert!(text_2027.contains("Total Bill Cost (2026 Rates): $"));
    assert!(!text_2027.contains("Total Bill Cost (2027 Rates): $"));

    // JSON output
    let json_no_flag: serde_json::Value = serde_json::from_str(&run_optimizer(&[
        "tests/csv/2026-04-28 - mixed case.csv",
        "--json",
    ]))
    .expect("valid JSON");
    assert!(
        json_no_flag["summary"]
            .get("yearly_cost_comparison")
            .is_none()
    );

    let json_with_flag: serde_json::Value = serde_json::from_str(&run_optimizer(&[
        "tests/csv/2026-04-28 - mixed case.csv",
        "--compare-years",
        "--json",
    ]))
    .expect("valid JSON");
    let total_cost = json_with_flag["summary"]["total_cost"].as_f64().unwrap();
    let cmp = json_with_flag["summary"]["yearly_cost_comparison"]
        .as_object()
        .expect("yearly_cost_comparison object");
    assert!(cmp.get("2026").is_none());
    let cost_2025 = cmp["2025"].as_f64().unwrap();
    let cost_2027 = cmp["2027"].as_f64().unwrap();
    assert!(
        cost_2025 < total_cost && cost_2027 > total_cost,
        "Expected 2025 ({cost_2025}) < 2026 ({total_cost}) < 2027 ({cost_2027})"
    );

    // Markdown output
    let md_with_flag = run_optimizer(&[
        "tests/csv/2026-04-28 - mixed case.csv",
        "--compare-years",
        "--markdown",
    ]);
    assert!(md_with_flag.contains("| Total Bill Cost | $389.23 |"));
    assert!(md_with_flag.contains("| Total Bill Cost (2025 Rates) | $"));
    assert!(!md_with_flag.contains("| Total Bill Cost (2026 Rates) | $"));
    assert!(md_with_flag.contains("| Total Bill Cost (2027 Rates) | $"));
}
