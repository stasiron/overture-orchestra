use std::collections::HashSet;

use super::gpu::{compute, parse_adapter_key, parse_engine_key, parse_pid};

const MIB: i64 = 1024 * 1024;

#[test]
fn parses_pdh_gpu_instance_names() {
    let eng = "pid_1836_luid_0x00000000_0x00010202_phys_0_eng_3_engtype_3D";
    assert_eq!(parse_pid(eng), Some(1836));
    assert_eq!(
        parse_adapter_key(eng),
        Some("luid_0x00000000_0x00010202_phys_0")
    );
    assert_eq!(parse_engine_key(eng), Some("eng_3_engtype_3D"));

    let vid = "pid_42_luid_0x00000000_0x0000F1A2_phys_1_eng_12_engtype_Video Decode";
    assert_eq!(parse_pid(vid), Some(42));
    assert_eq!(
        parse_adapter_key(vid),
        Some("luid_0x00000000_0x0000F1A2_phys_1")
    );
    assert_eq!(parse_engine_key(vid), Some("eng_12_engtype_Video Decode"));

    let adp = "luid_0x00000000_0x00010202_phys_0";
    assert_eq!(parse_pid(adp), None);
    assert_eq!(parse_adapter_key(adp), Some(adp));
    assert_eq!(parse_engine_key(adp), None);
    assert_eq!(parse_adapter_key("bogus"), None);
}

#[test]
fn aggregates_gpu_engines_and_picks_primary_adapter() {
    let a1 = "luid_0x00000000_0x00000001_phys_0";
    let a2 = "luid_0x00000000_0x00000002_phys_0";
    let adapter_mem = vec![(a1.into(), 200 * MIB), (a2.into(), 4000 * MIB)];
    let proc_mem = vec![
        (format!("pid_10_{a2}"), 1500 * MIB),
        (format!("pid_20_{a2}"), 500 * MIB),
        (format!("pid_99_{a2}"), 1000 * MIB),
        (format!("pid_10_{a1}"), 100 * MIB),
    ];
    let engines = vec![
        (format!("pid_10_{a2}_eng_0_engtype_3D"), 45.0),
        (format!("pid_20_{a2}_eng_0_engtype_3D"), 20.0),
        (format!("pid_99_{a2}_eng_0_engtype_3D"), 50.0),
        (format!("pid_10_{a2}_eng_1_engtype_Copy"), 30.0),
        (format!("pid_99_{a1}_eng_0_engtype_3D"), 95.0),
    ];
    let own: HashSet<u32> = [10, 20].into_iter().collect();
    let snap = compute(&adapter_mem, &proc_mem, &engines, &own);
    assert_eq!(snap.vram_used_mb, Some(4000));
    assert_eq!(snap.own_vram_mb, Some(2000));
    assert_eq!(snap.gpu_pct, Some(100.0));
    assert_eq!(snap.own_gpu_pct, Some(65.0));

    let first = compute(&adapter_mem, &proc_mem, &[], &own);
    assert_eq!((first.gpu_pct, first.own_gpu_pct), (None, None));
    assert_eq!(first.vram_used_mb, Some(4000));
    assert_eq!(first.own_vram_mb, Some(2000));
    assert_eq!(compute(&[], &[], &[], &own), Default::default());
}
