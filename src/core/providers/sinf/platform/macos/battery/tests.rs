use super::parse::{parse_battery_line, parse_pmset};

#[test]
fn parses_discharging_battery_with_remaining_time() {
    let line = " -InternalBattery-0 (id=7077987)\t36%; discharging; 2:07 remaining present: true";
    let b = parse_battery_line(line).expect("battery parses");
    assert_eq!(b.name, "InternalBattery-0");
    assert_eq!(b.percentage, 36.0);
    assert_eq!(b.state, "Discharging");
    assert_eq!(b.time_to_full, None);
    assert_eq!(b.time_to_empty, Some(127));
}

#[test]
fn parses_charging_battery_with_time_to_full() {
    let line = " -InternalBattery-0 (id=1)\t62%; charging; 0:43 remaining present: true";
    let b = parse_battery_line(line).expect("battery parses");
    assert_eq!(b.percentage, 62.0);
    assert_eq!(b.state, "Charging");
    assert_eq!(b.time_to_full, Some(43));
    assert_eq!(b.time_to_empty, None);
}

#[test]
fn parses_full_battery_on_ac() {
    let line = " -InternalBattery-0 (id=1)\t100%; charged; 0:00 remaining present: true";
    let b = parse_battery_line(line).expect("battery parses");
    assert_eq!(b.percentage, 100.0);
    assert_eq!(b.state, "Full");
    assert_eq!(b.time_to_full, None);
    assert_eq!(b.time_to_empty, None);
}

#[test]
fn parses_finishing_charge_and_ac_attached() {
    let line = " -InternalBattery-0 (id=1)\t99%; finishing charge; 0:00 remaining present: true";
    assert_eq!(parse_battery_line(line).unwrap().state, "Charging");
    let line = " -InternalBattery-0 (id=1)\t100%; AC attached; 0:00 remaining present: true";
    assert_eq!(parse_battery_line(line).unwrap().state, "AC attached");
}

#[test]
fn drops_absent_batteries_and_malformed_lines() {
    let absent = " -InternalBattery-0 (id=1)\t--%; present: false";
    assert!(parse_battery_line(absent).is_none());
    assert!(parse_battery_line("completely malformed").is_none());
}

#[test]
fn full_output_yields_all_present_batteries() {
    let text = "Now drawing from 'Battery Power'\n\
        -InternalBattery-0 (id=7077987)\t36%; discharging; 2:07 remaining present: true\n\
        -OtherBattery-1 (id=9)\t100%; charged; 0:00 remaining present: false\n";
    let bats = parse_pmset(text);
    assert_eq!(bats.len(), 1);
    assert_eq!(bats[0].name, "InternalBattery-0");
}
