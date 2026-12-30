use xtop_addon_api::model::BatteryInfo;

/// Parse `pmset -g batt` output into batteries.
///
/// Line shape: ` -Name (id=1234)\tPERCENT%; state; [H:MM remaining] present: BOOL`
/// Percent and state fields always exist; the time field only appears while
/// charging/discharging. Batteries whose line says `present: false` (or
/// lacks the marker) are dropped.
pub(super) fn parse_pmset(output: &str) -> Vec<BatteryInfo> {
    output.lines().filter_map(parse_battery_line).collect()
}

pub(super) fn parse_battery_line(line: &str) -> Option<BatteryInfo> {
    if !line.contains("present: true") {
        return None;
    }
    // Name ends at the "(id=" group.
    let name = line
        .split("(id=")
        .next()?
        .trim()
        .trim_start_matches(['-', '*'])
        .to_string();
    if name.is_empty() {
        return None;
    }
    // Status segment: after the "(id=...)" group, before "present:".
    let tail = line.split("(id=").nth(1)?;
    let status = tail.split_once(')')?.1.split("present:").next()?.trim();

    let mut percent = None;
    let mut state = String::new();
    let mut remaining = None;
    for (i, part) in status.split(';').enumerate() {
        let part = part.trim();
        if i == 0 {
            percent = part.strip_suffix('%').and_then(|p| p.parse::<f32>().ok());
            continue;
        }
        if part.is_empty() {
            continue;
        }
        if let Some(rest) = part.strip_suffix(" remaining") {
            if let Some((h, m)) = rest.split_once(':') {
                if let (Ok(h), Ok(m)) = (h.parse::<u64>(), m.parse::<u64>()) {
                    remaining = Some(h * 60 + m);
                }
            }
            continue;
        }
        if state.is_empty() {
            state = part.to_string();
        }
    }

    let (model_state, time_to_full, time_to_empty) = match state.as_str() {
        "charging" => ("Charging", remaining, None),
        "discharging" => ("Discharging", None, remaining),
        "charged" => ("Full", None, None),
        "finishing charge" => ("Charging", remaining, None),
        "AC attached" => ("AC attached", None, None),
        "not charging" => ("Not charging", None, None),
        other => (other, None, None),
    };

    Some(BatteryInfo {
        name,
        percentage: percent.unwrap_or(0.0).clamp(0.0, 100.0),
        state: model_state.to_string(),
        time_to_full,
        time_to_empty,
        health: 0.0,
        cycle_count: None,
    })
}
