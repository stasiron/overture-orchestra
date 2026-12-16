use super::*;

const SAMPLE: &str = r#"{"status":"SUCCESS","usage":{"total_tokens":0},"command":{"name":"usage","data":{"groups":[
 {"name":"Gemini Models","buckets":[
   {"id":"gemini-weekly","window":"weekly","remaining_fraction":0.75,"reset_time":"2026-12-21T13:35:34Z"},
   {"id":"gemini-5h","window":"5h","remaining_fraction":1,"reset_time":"2026-12-16T22:39:53.120Z"}]},
 {"name":"Claude and GPT models","buckets":[
   {"id":"3p-weekly","window":"weekly","remaining_fraction":1}]}]}}}"#;

#[test]
fn parses_utc_times() {
    assert_eq!(iso_ms("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(iso_ms("2000-03-01T00:00:01Z"), Some(951_868_801_000));
    assert_eq!(iso_ms("2026-12-21T13:35:34Z"), Some(1_797_860_134_000));
    assert_eq!(iso_ms("2026-12-21 13:35:34"), None);
    assert_eq!(iso_ms(""), None);
}

#[test]
fn reads_groups_and_windows() {
    let u = parse(SAMPLE, 5).unwrap();
    assert_eq!(u.at_ms, 5);
    assert_eq!(u.groups.len(), 2);
    let g = &u.groups[0];
    assert_eq!(g.name, "Gemini Models");
    let week = g.weekly.clone().unwrap();
    assert_eq!(week.used_pct, 25.0);
    assert_eq!(week.resets_at_ms, Some(1_797_860_134_000));
    assert_eq!(g.five_hour.clone().unwrap().used_pct, 0.0);
    let other = &u.groups[1];
    assert!(other.five_hour.is_none());
    assert_eq!(other.weekly.clone().unwrap().resets_at_ms, None);
}

#[test]
fn rejects_other_output() {
    assert!(parse("Gemini Models\tWeekly\t97%", 1).is_none());
    assert!(parse(r#"{"command":{}}"#, 1).is_none());
}
