use super::*;

const NVIDIA: &str = "NVIDIA GeForce RTX 3060 Ti, 8192 MiB, 5250 MiB\r\n";

const NAMES: &str = "\r
HKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}\\0000\r
    DriverDesc    REG_SZ    NVIDIA GeForce RTX 3060 Ti\r
\r
HKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}\\0001\r
    DriverDesc    REG_SZ    spacedesk Graphics Adapter\r
\r
End of search: 2 match(es) found.\r
";

const MEMORY: &str = "\r
HKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}\\0000\r
    HardwareInformation.qwMemorySize    REG_QWORD    0x200000000\r
\r
End of search: 1 match(es) found.\r
";

fn gpu(name: &str, vram: Option<u64>, source: GpuSource) -> Gpu {
    Gpu {
        name: name.into(),
        vram_mb: vram,
        free_mb: None,
        source,
    }
}

#[test]
fn nvidia_smi_line() {
    let gpus = parse_nvidia_smi(NVIDIA);
    assert_eq!(gpus.len(), 1);
    assert_eq!(gpus[0].name, "NVIDIA GeForce RTX 3060 Ti");
    assert_eq!(gpus[0].vram_mb, Some(8192));
    assert_eq!(gpus[0].free_mb, Some(5250));
    assert_eq!(gpus[0].source, GpuSource::NvidiaSmi);
}

#[test]
fn nvidia_smi_two_cards_odd_values_and_noise() {
    let out = "A, B card, 24564 MiB, [N/A]\nRTX 4090, 24564, 100\n\ngarbage\n";
    let gpus = parse_nvidia_smi(out);
    assert_eq!(gpus.len(), 2);
    assert_eq!(gpus[0].name, "A, B card");
    assert_eq!((gpus[0].vram_mb, gpus[0].free_mb), (Some(24564), None));
    assert_eq!((gpus[1].vram_mb, gpus[1].free_mb), (Some(24564), Some(100)));
}

#[test]
fn registry_joins_names_and_64_bit_memory() {
    let gpus = combine_registry(NAMES, MEMORY);
    assert_eq!(
        gpus,
        vec![
            gpu(
                "NVIDIA GeForce RTX 3060 Ti",
                Some(8192),
                GpuSource::Registry
            ),
            gpu("spacedesk Graphics Adapter", None, GpuSource::Registry),
        ]
    );
}

#[test]
fn registry_ignores_non_adapter_keys_and_other_types() {
    let out = "HKEY_LOCAL_MACHINE\\X\\{c}\\Properties\r\n    DriverDesc    REG_SZ    Nope\r\n\
               HKEY_LOCAL_MACHINE\\X\\{c}\\0002\r\n    DriverDesc    REG_SZ    Two  spaces    inside\r\n";
    let names = parse_registry_values(out, "DriverDesc");
    assert_eq!(names.len(), 1);
    assert_eq!(names["0002"].1, "Two  spaces    inside");
    let mem = "HKEY_LOCAL_MACHINE\\X\\{c}\\0002\r\n    HardwareInformation.qwMemorySize    REG_BINARY    00\r\n";
    assert_eq!(combine_registry(out, mem)[0].vram_mb, None);
}

#[test]
fn cards_without_memory_are_dropped() {
    let kept = keep_real(combine_registry(NAMES, MEMORY));
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].name, "NVIDIA GeForce RTX 3060 Ti");
    assert!(keep_real(vec![gpu("zero", Some(0), GpuSource::Registry)]).is_empty());
}

#[test]
fn nvidia_first_then_registry() {
    let reg = || combine_registry(NAMES, MEMORY);
    let nv = parse_nvidia_smi(NVIDIA);
    assert_eq!(pick(Some(nv.clone()), || panic!("registry not needed")), nv);
    assert_eq!(pick(None, reg)[0].source, GpuSource::Registry);
    assert_eq!(pick(Some(Vec::new()), reg).len(), 1);
}

#[test]
fn serializes_like_the_ts_contract() {
    let hw = Hardware {
        gpus: parse_nvidia_smi(NVIDIA),
        ram_mb: 32768,
    };
    let json = serde_json::to_value(&hw).unwrap();
    assert_eq!(json["ramMb"], 32768);
    assert_eq!(json["gpus"][0]["vramMb"], 8192);
    assert_eq!(json["gpus"][0]["source"], "nvidia-smi");
    assert_eq!(
        serde_json::to_value(GpuSource::Registry).unwrap(),
        "registry"
    );
}

#[cfg(windows)]
#[test]
fn this_computer_has_ram_and_only_real_cards() {
    let hw = detect();
    assert!(hw.ram_mb > 0);
    assert!(hw.gpus.iter().all(|g| g.vram_mb.is_some_and(|mb| mb > 0)));
}
