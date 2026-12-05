//! The title's level-of-detail and culling settings, overridden at load
//! (`VICTORY_LOD_SCALE`, `VICTORY_SMALL_CULL`, `VICTORY_VEHICLE_LOD_BIAS`;
//! each off without it): fewer and cheaper draws for the submitting thread.
//!
//! The title reads them from its own settings (`settings.xml` in its storage,
//! `advancedGraphics`: `lodScale`, `smallCullThreshold`, `vehicleLodBias`),
//! and the same values can be set there with no code at all
//! (with the title closed). These switches do it without touching the
//! title's files, for A/B runs and launch scripts: the places in
//! `CSettingsManager::ApplySettings` (+0x22434a0, game_scarlett_master.exe
//! 1.0.2.1, the function `crate::resolution` changes the output size in)
//! that copy each value from the live settings into the global the engine
//! reads are made to store the value asked for instead. Each place is
//! compared byte for byte first and left alone, said so, if it differs.
//!
//! The title does not leave the scale there: something stores 1.0 into it
//! later (its LOD start-up, +0x1df5040, does; seen once, some 40 s into a
//! run), while the distance made of it stays. So [`apply_asked`] also keeps
//! the globals at what was asked for the rest of the run ([`hold`]).
//!
//! What the picture loses: `lodScale` sets the distance to which the
//! detailed models are drawn, `clamp(lodScale, 0, 1) * 950 + 50` metres
//! (1.0 is 1,000 m; 0.35 is 382 m), so lower-detail models and their pop
//! come nearer. `smallCullThreshold` (1.0 as the title ships) culls small
//! objects sooner the higher it is. `vehicleLodBias` (0.0) picks lower
//! vehicle models the higher it is.

use crate::frame_rate::Patched;
use crate::resolution::Site;

/// The global the engine reads the world LOD scale from; written by
/// [`LOD_SCALE`], then turned into a distance (`clamp(s, 0, 1) * 950 + 50`
/// into +0x6b520b0) by the call that follows it (+0x5edebc0), from `xmm0`.
pub(crate) const LOD_SCALE_GLOBAL: usize = 0xa15e200;
/// The distance detailed models reach, in metres, made of it ([`LOD_SCALE`]).
pub(crate) const LOD_METRES_GLOBAL: usize = 0x6b520b0;
/// The small-object cull threshold's global ([`SMALL_CULL`]).
pub(crate) const SMALL_CULL_GLOBAL: usize = 0x684984c;
/// The vehicle LOD bias's global, stored by its setter +0x5eef340 (`vmovss
/// [+0x8fe0850], xmm0; ret`), which [`VEHICLE_LOD_BIAS`] calls.
pub(crate) const VEHICLE_LOD_BIAS_GLOBAL: usize = 0x8fe0850;
#[cfg(test)]
pub(crate) const VEHICLE_LOD_BIAS_SETTER: usize = 0x5eef340;

/// +0x224360a: `vmovss xmm0, [rsi+0xd4]` (the settings' `lodScale`) ;
/// `vmovss [+0xa15e200], xmm0`.
pub(crate) const LOD_SCALE: Site = Site {
    at: 0x224360a,
    what: "world LOD scale",
    bytes: &[
        0xc5, 0xfa, 0x10, 0x86, 0xd4, 0x00, 0x00, 0x00, // vmovss xmm0, [rsi+0xd4]
        0xc5, 0xfa, 0x11, 0x05, 0xe6, 0xab, 0xf1, 0x07, // vmovss [rip+0x7f1abe6], xmm0
    ],
};

/// +0x2243651: `vmovss xmm0, [rsi+0x10c]` (`smallCullThreshold`) ;
/// `vmovss [+0x684984c], xmm0`.
pub(crate) const SMALL_CULL: Site = Site {
    at: 0x2243651,
    what: "small-object cull threshold",
    bytes: &[
        0xc5, 0xfa, 0x10, 0x86, 0x0c, 0x01, 0x00, 0x00, // vmovss xmm0, [rsi+0x10c]
        0xc5, 0xfa, 0x11, 0x05, 0xeb, 0x61, 0x60, 0x04, // vmovss [rip+0x46061eb], xmm0
    ],
};

/// +0x2243720: `vmovss xmm0, [rsi+0x184]` (`vehicleLodBias`) ; `call
/// +0x5eef340`.
pub(crate) const VEHICLE_LOD_BIAS: Site = Site {
    at: 0x2243720,
    what: "vehicle LOD bias",
    bytes: &[
        0xc5, 0xfa, 0x10, 0x86, 0x84, 0x01, 0x00, 0x00, // vmovss xmm0, [rsi+0x184]
        0xe8, 0x13, 0xbc, 0xca, 0x03, // call +0x5eef340
    ],
};

// 05/12 (copia local): RAGE 9 switches portados do upstream PR #113 (de xmem
// PR #211), cada um desligado sem a variavel. Sem VICTORY_ITER_TIER.

/// +0x1ce8bb0: `GetShadowMapResolution`.
pub(crate) const SHADOW_RES: Site = Site {
    at: 0x1ce8bb0,
    what: "shadow map resolution",
    bytes: &[
        0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x20, // push rsi ; push rdi ; push rbx ; sub rsp, 20h
        0xbe, 0x00, 0x04, 0x00, 0x00, // mov esi, 400h
        0x83, 0xfa, 0x03, // cmp edx, 3
        0x77, 0x0d, // ja +0x0d
        0x89, 0xd0, // mov eax, edx
        0x4c, 0x8d, 0x15, 0x2e, 0x64, 0x6f, 0x04, // lea r10, [rip+0x46f642e]
        0x41, 0x8b, 0x34, 0x82, // mov esi, [r10+rax*4]
        0x48, 0x8b, 0x7c, 0x24, 0x60, // mov rdi, [rsp+60h]
    ],
};

/// +0x5705b63: `mov dword [rip+0x2dd72cb], 4` (the sun's shadow cascades).
pub(crate) const SHADOW_CASCADE_COUNT: Site = Site {
    at: 0x5705b63,
    what: "shadow cascade count",
    bytes: &[0xc7, 0x05, 0xcb, 0x72, 0xdd, 0x02, 0x04, 0x00, 0x00, 0x00],
};

/// +0x5ad09fd: `vmovss xmm0, [rsi+0x1c4]` (the extended shadow distance).
pub(crate) const SHADOW_DIST_EXT: Site = Site {
    at: 0x5ad09fd,
    what: "extended shadow distance",
    bytes: &[0xc5, 0xfa, 0x10, 0x86, 0xc4, 0x01, 0x00, 0x00],
};

/// +0x5ad0a66: `vmovss xmm0, [rsi+0xbc]` (the 4-cascade shadow distance).
pub(crate) const SHADOW_DIST_CASCADES: Site = Site {
    at: 0x5ad0a66,
    what: "4-cascade shadow distance",
    bytes: &[0xc5, 0xfa, 0x10, 0x86, 0xbc, 0x00, 0x00, 0x00],
};

/// +0x1c9bea0: the volumetric/reflection map resolution setter.
pub(crate) const VOLUMETRIC_RES: Site = Site {
    at: 0x1c9bea0,
    what: "volumetric/reflection map resolution",
    bytes: &[
        0x31, 0xc0, 0x85, 0xc9, 0xb9, 0x80, 0x00, 0x00, 0x00, // xor eax, eax ; test ecx, ecx ; mov ecx, 80h
        0xc6, 0x05, 0xc4, 0x8b, 0x8b, 0x06, 0x01, // mov byte [rip+0x68b8bc4], 1
        0x0f, 0x9f, 0xc0, // setg al
        0xc4, 0xe2, 0x79, 0xf7, 0xc9, // shlx ecx, ecx, eax
        0x89, 0x05, 0x82, 0x57, 0x8b, 0x06, // mov [rip+0x68b5782], eax
        0x83, 0xc0, 0x07, // add eax, 7
        0x89, 0x0d, 0x61, 0x57, 0x8b, 0x06, // mov [rip+0x68b5761], ecx
        0x89, 0x05, 0x5f, 0x57, 0x8b, 0x06, // mov [rip+0x68b575f], eax
        0xc3, // ret
    ],
};

/// +0x22436e9: `mov cl, [rsi+0x17c]` (`treeTessellationEnabled`) ; `call`.
pub(crate) const TREE_TESS_CALL: Site = Site {
    at: 0x22436e9,
    what: "tree tessellation",
    bytes: &[
        0x8a, 0x8e, 0x7c, 0x01, 0x00, 0x00, // mov cl, [rsi+17ch]
        0xe8, 0x8c, 0x82, 0xc7, 0x03, // call +0x3c7828c
    ],
};

/// The table the squared world LOD0/LOD1/LOD2 distances are read from.
const WORLD_LOD_TABLE_RVA: usize = 0x7453e24;

/// +0x4fd06cb: the three squared world LOD distances, each read from the
/// table, squared, multiplied by the input in `xmm0` (its low lane) and
/// stored to `[rax]`, `[rax+4]`, `[rax+8]`.
pub(crate) const WORLD_LOD_DIST_SCALE: Site = Site {
    at: 0x4fd06cb,
    what: "world LOD distance scale",
    bytes: &[
        0xc5, 0xfa, 0x10, 0x0d, 0x51, 0x37, 0x48, 0x02, // vmovss xmm1, [rip+0x2483751]
        0x48, 0x8b, 0x07, // mov rax, [rdi]
        0xc5, 0xf2, 0x59, 0xc9, // vmulss xmm1, xmm1, xmm1
        0xc5, 0xf2, 0x59, 0xc8, // vmulss xmm1, xmm1, xmm0
        0xc5, 0xfa, 0x11, 0x08, // vmovss [rax], xmm1
        0xc5, 0xfa, 0x10, 0x0d, 0x3e, 0x37, 0x48, 0x02, // vmovss xmm1, [rip+0x248373e]
        0xc5, 0xf2, 0x59, 0xc9, // vmulss xmm1, xmm1, xmm1
        0xc5, 0xf2, 0x59, 0xc8, // vmulss xmm1, xmm1, xmm0
        0xc5, 0xfa, 0x11, 0x48, 0x04, // vmovss [rax+4], xmm1
        0xc5, 0xfa, 0x10, 0x0d, 0x2d, 0x37, 0x48, 0x02, // vmovss xmm1, [rip+0x248372d]
        0xc5, 0xf2, 0x59, 0xc9, // vmulss xmm1, xmm1, xmm1
        0xc5, 0xf2, 0x59, 0xc0, // vmulss xmm1, xmm1, xmm0
        0xc5, 0xfa, 0x11, 0x40, 0x08, // vmovss [rax+8], xmm1
    ],
};

/// `rel32` from the end of an instruction at image offset `next` to `to`.
fn rel(to: usize, next: usize) -> [u8; 4] {
    ((to as i64 - next as i64) as i32).to_le_bytes()
}

/// What goes at [`LOD_SCALE`] (16 bytes): `mov eax, scale ; mov
/// [+0xa15e200], eax ; vmovd xmm0, eax ; nop`, so the call after it is
/// handed the same value in `xmm0`.
pub(crate) fn lod_scale_code(scale: f32) -> Vec<u8> {
    let mut c = vec![0xb8];
    c.extend(scale.to_bits().to_le_bytes());
    c.extend([0x89, 0x05]);
    c.extend(rel(LOD_SCALE_GLOBAL, LOD_SCALE.at + c.len() + 4));
    c.extend([0xc5, 0xf9, 0x6e, 0xc0, 0x90]);
    c
}

/// `mov dword [rip+d], value` storing to `global` from an instruction at
/// `at`, padded with `nop` to `len` bytes.
fn store_code(at: usize, global: usize, value: f32, len: usize) -> Vec<u8> {
    let mut c = vec![0xc7, 0x05];
    // (The displacement counts from the end of the instruction, past its
    // four bytes of value.)
    c.extend(rel(global, at + c.len() + 8));
    c.extend(value.to_bits().to_le_bytes());
    c.resize(len, 0x90);
    c
}

/// What goes at [`SMALL_CULL`] (16 bytes): the threshold stored to its
/// global.
pub(crate) fn small_cull_code(threshold: f32) -> Vec<u8> {
    store_code(SMALL_CULL.at, SMALL_CULL_GLOBAL, threshold, SMALL_CULL.bytes.len())
}

/// What goes at [`VEHICLE_LOD_BIAS`] (13 bytes): the bias stored to the
/// global its setter writes, the setter not called.
pub(crate) fn vehicle_lod_bias_code(bias: f32) -> Vec<u8> {
    store_code(VEHICLE_LOD_BIAS.at, VEHICLE_LOD_BIAS_GLOBAL, bias, VEHICLE_LOD_BIAS.bytes.len())
}

/// What goes at [`SHADOW_RES`] for `resolution` (512, 768, 1024, 1280, 1536
/// or 2048; `None` otherwise).
fn shadow_res_code(resolution: u32) -> Option<Vec<u8>> {
    let mut code = SHADOW_RES.bytes.to_vec();
    let table_index = match resolution {
        512 | 768 => {
            code[7] = 0xbe; // mov esi, resolution
            code[8..12].copy_from_slice(&resolution.to_le_bytes());
            None
        }
        1024 => None,
        1280 => Some(1u32),
        1536 => Some(0),
        2048 => Some(2),
        _ => return None,
    };
    match table_index {
        // `mov edx, index ; mov eax, edx`, then the table lookup.
        Some(index) => {
            code[12] = 0xba;
            code[13..17].copy_from_slice(&index.to_le_bytes());
            code[17..19].copy_from_slice(&[0x89, 0xd0]);
        }
        // `mov edx, 1 ; jmp +0x0b`, past the table lookup.
        None => code[12..19].copy_from_slice(&[0xba, 0x01, 0x00, 0x00, 0x00, 0xeb, 0x0b]),
    }
    Some(code)
}

/// What goes at [`SHADOW_CASCADE_COUNT`] for `cascades`, 1 to 3.
fn shadow_cascade_code(cascades: u32) -> Option<Vec<u8>> {
    if !(1..=3).contains(&cascades) {
        return None;
    }
    let mut code = SHADOW_CASCADE_COUNT.bytes.to_vec();
    code[6..10].copy_from_slice(&cascades.to_le_bytes());
    Some(code)
}

/// `vxorps xmm0, xmm0, xmm0` in place of a shadow distance read.
fn shadow_dist_min_code() -> Vec<u8> {
    vec![0xc5, 0xf8, 0x57, 0xc0, 0x90, 0x90, 0x90, 0x90]
}

/// [`VOLUMETRIC_RES`] with `setg al` made nops (128 px, 7 mips).
fn low_volumetric_code() -> Vec<u8> {
    let mut code = VOLUMETRIC_RES.bytes.to_vec();
    code[16..19].copy_from_slice(&[0x90, 0x90, 0x90]);
    code
}

/// [`TREE_TESS_CALL`] with `mov cl, 0` in place of the setting's read.
fn tree_tess_off_code() -> Vec<u8> {
    let mut code = TREE_TESS_CALL.bytes.to_vec();
    code[0..6].copy_from_slice(&[0xb1, 0x00, 0x90, 0x90, 0x90, 0x90]);
    code
}

/// What goes at [`WORLD_LOD_DIST_SCALE`] (65 bytes) for `scale`: the same
/// three stores, each `scale * scale` times the title's, and the registers
/// the title's code leaves (`rax`, `xmm0` = the last value stored, `xmm1` =
/// the last squared table entry) left the same. (Local version: upstream's
/// multiplied all lanes of `xmm0`, of which the title's code uses only the
/// low one, and left `xmm0` as it came where the title's code changes it.)
fn world_dist_scale_code(scale: f32) -> Vec<u8> {
    let at = WORLD_LOD_DIST_SCALE.at;
    let disp = |target: usize, end: usize| ((target as i64 - (at + end) as i64) as i32).to_le_bytes();
    let mut c = Vec::with_capacity(WORLD_LOD_DIST_SCALE.bytes.len());
    c.push(0xb8); // mov eax, scale * scale
    c.extend_from_slice(&(scale * scale).to_bits().to_le_bytes());
    c.extend_from_slice(&[0xc5, 0xf9, 0x6e, 0xc8]); // vmovd xmm1, eax
    c.extend_from_slice(&[0xc5, 0xfa, 0x59, 0xc1]); // vmulss xmm0, xmm0, xmm1
    c.extend_from_slice(&[0xc4, 0xe2, 0x79, 0x18, 0xc8]); // vbroadcastss xmm1, xmm0
    for end in [26usize, 34] {
        c.extend_from_slice(&[0xc5, 0xf0, 0x59, 0x0d]); // vmulps xmm1, xmm1, [rip+table]
        c.extend_from_slice(&disp(WORLD_LOD_TABLE_RVA, end));
    }
    c.extend_from_slice(&[0x48, 0x8b, 0x07]); // mov rax, [rdi]
    c.extend_from_slice(&[0xc5, 0xf8, 0x13, 0x08]); // vmovlps [rax], xmm1
    c.extend_from_slice(&[0xc4, 0xe3, 0x79, 0x21, 0xc1, 0x8e]); // vinsertps xmm0, xmm0, xmm1, 0x8e (lane 2, rest zero)
    c.extend_from_slice(&[0xc5, 0xfa, 0x11, 0x40, 0x08]); // vmovss [rax+8], xmm0
    c.extend_from_slice(&[0xc5, 0xfa, 0x10, 0x0d]); // vmovss xmm1, [rip+table+8]
    c.extend_from_slice(&disp(WORLD_LOD_TABLE_RVA + 8, 60));
    c.extend_from_slice(&[0xc5, 0xf2, 0x59, 0xc9]); // vmulss xmm1, xmm1, xmm1
    c.resize(WORLD_LOD_DIST_SCALE.bytes.len(), 0x90);
    c
}

/// A number in `range`; unset, empty, `0` or `off` is `None` (the title's
/// own value), as is anything else (said why).
fn asked(var: &str, range: std::ops::RangeInclusive<f32>) -> Option<f32> {
    let spec = std::env::var(var).ok()?;
    let value = parse(&spec, range.clone());
    if value.is_none() && !is_off(&spec) {
        eprintln!(
            "VIctory: {var}={spec}: expected {} to {}, or 0/off for the title's own",
            range.start(),
            range.end()
        );
    }
    value
}

fn is_off(spec: &str) -> bool {
    let s = spec.trim();
    s.is_empty() || s == "0" || s.eq_ignore_ascii_case("off")
}

pub(crate) fn parse(spec: &str, range: std::ops::RangeInclusive<f32>) -> Option<f32> {
    if is_off(spec) {
        return None;
    }
    spec.trim()
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite() && *v != 0.0 && range.contains(v))
}

/// `VICTORY_LOD_SCALE=<s>`, 0.05 to 1.0 (e.g. 0.35 or 0.25).
pub(crate) fn asked_lod_scale() -> Option<f32> {
    asked("VICTORY_LOD_SCALE", 0.05..=1.0)
}

/// `VICTORY_SMALL_CULL=<t>`, 0.25 to 16 (the title's own 1.0; e.g. 2.5 or 3.5).
pub(crate) fn asked_small_cull() -> Option<f32> {
    asked("VICTORY_SMALL_CULL", 0.25..=16.0)
}

/// `VICTORY_VEHICLE_LOD_BIAS=<b>`, -2 to 4 (the title's own 0.0; e.g. 0.5 or 1.5).
pub(crate) fn asked_vehicle_lod_bias() -> Option<f32> {
    asked("VICTORY_VEHICLE_LOD_BIAS", -2.0..=4.0)
}

/// `VICTORY_WORLD_DIST_SCALE=<s>`, 0.05 to 1.0: the world LOD0/1/2 distances
/// times `s` (their squares times `s * s`).
fn asked_world_dist_scale() -> Option<f32> {
    asked("VICTORY_WORLD_DIST_SCALE", 0.05..=1.0)
}

/// A whole number among `allowed` from `var`; unset or off is `None`.
fn asked_u32(var: &str, allowed: &[u32]) -> Option<u32> {
    let spec = std::env::var(var).ok()?;
    if is_off(&spec) {
        return None;
    }
    let v = spec.trim().parse::<u32>().ok().filter(|v| allowed.contains(v));
    if v.is_none() {
        eprintln!("VIctory: {var}={spec}: expected one of {allowed:?}");
    }
    v
}

/// Whether `var` is on (`1`, `on`, `true`, `yes`, `low`, `min`).
fn asked_on(var: &str) -> bool {
    std::env::var(var).is_ok_and(|s| {
        matches!(s.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true" | "yes" | "low" | "min")
    })
}

/// Keeps `held` (globals by their offsets, and their values) at those values:
/// looked at twice a second, put back if the title stored another, and said
/// the first times.
#[cfg(windows)]
fn hold(base: usize, held: Vec<(usize, f32)>) {
    let spawned = std::thread::Builder::new().name("victory-lod".into()).spawn(move || {
        let mut said = 0;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(500));
            for &(offset, value) in &held {
                let at = (base + offset) as *mut u32;
                // SAFETY: an aligned global in the data of the title's
                // image, which stays mapped; the title reads and writes
                // it with plain 32-bit loads and stores as well.
                let was = f32::from_bits(unsafe { at.read_volatile() });
                if was == value {
                    continue;
                }
                // SAFETY: as above.
                unsafe { at.write_volatile(value.to_bits()) };
                if said < 16 {
                    said += 1;
                    tracing::info!(
                        global = format_args!("{offset:#x}"),
                        was,
                        now = value,
                        "detail: put back to what was asked"
                    );
                }
            }
        }
    });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "detail: no thread to keep the values asked for");
    }
}

/// What a switch asks: the place, its code, its value for the log, and the
/// globals kept at their values.
#[cfg(windows)]
type Asked = (&'static Site, Vec<u8>, String, Vec<(usize, f32)>);

/// Applies what the switches ask for, and keeps it so ([`hold`]); a line
/// each in the log and on standard output.
///
/// # Safety
/// The image of `size` bytes at `base` stays mapped and no thread runs its
/// code yet.
#[cfg(windows)]
pub unsafe fn apply_asked(base: usize, size: usize) {
    let mut asked: Vec<Asked> = Vec::new();
    if let Some(s) = asked_lod_scale() {
        let metres = s.clamp(0.0, 1.0) * 950.0 + 50.0;
        asked.push((
            &LOD_SCALE,
            lod_scale_code(s),
            format!("{s} ({metres:.0} m)"),
            vec![(LOD_SCALE_GLOBAL, s), (LOD_METRES_GLOBAL, metres)],
        ));
    }
    if let Some(t) = asked_small_cull() {
        asked.push((&SMALL_CULL, small_cull_code(t), format!("{t}"), vec![(SMALL_CULL_GLOBAL, t)]));
    }
    if let Some(b) = asked_vehicle_lod_bias() {
        asked.push((
            &VEHICLE_LOD_BIAS,
            vehicle_lod_bias_code(b),
            format!("{b}"),
            vec![(VEHICLE_LOD_BIAS_GLOBAL, b)],
        ));
    }
    if let Some(r) = asked_u32("VICTORY_LOW_SHADOWS", &[512, 768, 1024, 1280, 1536, 2048]) {
        if let Some(code) = shadow_res_code(r) {
            asked.push((&SHADOW_RES, code, format!("{r}px"), Vec::new()));
        }
    }
    if let Some(n) = asked_u32("VICTORY_SHADOW_CASCADES", &[1, 2, 3]) {
        if let Some(code) = shadow_cascade_code(n) {
            asked.push((&SHADOW_CASCADE_COUNT, code, format!("{n}"), Vec::new()));
        }
    }
    if asked_on("VICTORY_SHADOW_DIST") {
        asked.push((&SHADOW_DIST_EXT, shadow_dist_min_code(), "min".into(), Vec::new()));
        asked.push((&SHADOW_DIST_CASCADES, shadow_dist_min_code(), "min".into(), Vec::new()));
    }
    if asked_on("VICTORY_LOW_VOLUMETRIC") {
        asked.push((&VOLUMETRIC_RES, low_volumetric_code(), "128px/7mips".into(), Vec::new()));
    }
    if asked_on("VICTORY_TREE_TESS") {
        asked.push((&TREE_TESS_CALL, tree_tess_off_code(), "off".into(), Vec::new()));
    }
    if let Some(s) = asked_world_dist_scale() {
        asked.push((&WORLD_LOD_DIST_SCALE, world_dist_scale_code(s), format!("{s:.2}"), Vec::new()));
    }
    let mut held = Vec::new();
    for (site, code, value, globals) in asked {
        // SAFETY: the caller's promise.
        let done = unsafe { crate::resolution::write(base, size, site, &code) };
        let offset = format!("{:#x}", site.at);
        match done {
            Patched::Done => {
                tracing::info!(site = %offset, what = site.what, value, "detail: patched");
            }
            Patched::Differs => {
                tracing::warn!(
                    site = %offset,
                    what = site.what,
                    "detail: not patched, the title's bytes there are not the ones expected (another build?)"
                );
            }
            Patched::Failed(why) => {
                tracing::warn!(site = %offset, what = site.what, why, "detail: not patched");
            }
        }
        println!("detail: {} ({value}) at title+{offset}: {done:?}", site.what);
        // (Only in the build whose code writes these globals.)
        if done == Patched::Done {
            held.extend(globals);
        }
    }
    if !held.is_empty() {
        hold(base, held);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the `rel32` ending at `end` of `code` placed at `at` points.
    fn target(at: usize, code: &[u8], end: usize) -> usize {
        (at as i64 + end as i64 + i64::from(i32::from_le_bytes(code[end - 4..end].try_into().unwrap()))) as usize
    }

    #[test]
    fn the_places_are_the_titles_reads_of_its_settings() {
        // Each stores (or calls) where the module says.
        assert_eq!(target(LOD_SCALE.at, LOD_SCALE.bytes, 16), LOD_SCALE_GLOBAL);
        assert_eq!(target(SMALL_CULL.at, SMALL_CULL.bytes, 16), SMALL_CULL_GLOBAL);
        assert_eq!(target(VEHICLE_LOD_BIAS.at, VEHICLE_LOD_BIAS.bytes, 13), VEHICLE_LOD_BIAS_SETTER);
        // Inside ApplySettings, after the output size block `crate::resolution` changes.
        let output_end = crate::resolution::OUTPUT.at + crate::resolution::OUTPUT.bytes.len();
        assert!([LOD_SCALE.at, SMALL_CULL.at, VEHICLE_LOD_BIAS.at].iter().all(|&at| at >= output_end));
    }

    #[test]
    fn the_codes_store_the_value_where_the_title_did() {
        let lod = lod_scale_code(0.35);
        assert_eq!(lod.len(), LOD_SCALE.bytes.len());
        assert_eq!(lod[0], 0xb8);
        assert_eq!(f32::from_bits(u32::from_le_bytes(lod[1..5].try_into().unwrap())), 0.35);
        assert_eq!(lod[5..7], [0x89, 0x05]);
        assert_eq!(target(LOD_SCALE.at, &lod, 11), LOD_SCALE_GLOBAL);
        assert_eq!(lod[11..], [0xc5, 0xf9, 0x6e, 0xc0, 0x90], "vmovd xmm0, eax ; nop");

        for (site, global, code) in [
            (&SMALL_CULL, SMALL_CULL_GLOBAL, small_cull_code(2.5)),
            (&VEHICLE_LOD_BIAS, VEHICLE_LOD_BIAS_GLOBAL, vehicle_lod_bias_code(-0.5)),
        ] {
            assert_eq!(code.len(), site.bytes.len());
            assert_eq!(code[..2], [0xc7, 0x05], "mov dword [rip+d], imm32");
            // The displacement counts from the end of the 10-byte instruction.
            let disp = i32::from_le_bytes(code[2..6].try_into().unwrap());
            assert_eq!((site.at as i64 + 10 + i64::from(disp)) as usize, global);
            assert!(code[10..].iter().all(|&b| b == 0x90));
        }
        assert_eq!(f32::from_bits(u32::from_le_bytes(small_cull_code(2.5)[6..10].try_into().unwrap())), 2.5);
        assert_eq!(f32::from_bits(u32::from_le_bytes(vehicle_lod_bias_code(-0.5)[6..10].try_into().unwrap())), -0.5);
    }

    #[test]
    fn switches_parse() {
        assert_eq!(parse("0.35", 0.05..=1.0), Some(0.35));
        assert_eq!(parse(" 1 ", 0.05..=1.0), Some(1.0));
        assert_eq!(parse("0", 0.05..=1.0), None);
        assert_eq!(parse("off", 0.05..=1.0), None);
        assert_eq!(parse("", 0.05..=1.0), None);
        assert_eq!(parse("1.5", 0.05..=1.0), None);
        assert_eq!(parse("0.01", 0.05..=1.0), None);
        assert_eq!(parse("nan", 0.05..=1.0), None);
        assert_eq!(parse("-0.5", -2.0..=4.0), Some(-0.5));
        assert_eq!(parse("3.5", 0.25..=16.0), Some(3.5));
    }

    #[test]
    fn rage9_codes_fit_their_sites() {
        // The title's own table addresses, from its three loads.
        let b = WORLD_LOD_DIST_SCALE.bytes;
        for (start, entry) in [(0usize, 0usize), (23, 4), (44, 8)] {
            let d = i32::from_le_bytes(b[start + 4..start + 8].try_into().unwrap());
            assert_eq!((WORLD_LOD_DIST_SCALE.at as i64 + start as i64 + 8 + i64::from(d)) as usize, WORLD_LOD_TABLE_RVA + entry);
        }
        let c = world_dist_scale_code(0.5);
        assert_eq!(c.len(), 65);
        assert_eq!(f32::from_bits(u32::from_le_bytes(c[1..5].try_into().unwrap())), 0.25);
        for (start, target) in [(18usize, WORLD_LOD_TABLE_RVA), (26, WORLD_LOD_TABLE_RVA), (52, WORLD_LOD_TABLE_RVA + 8)] {
            let d = i32::from_le_bytes(c[start + 4..start + 8].try_into().unwrap());
            assert_eq!((WORLD_LOD_DIST_SCALE.at as i64 + start as i64 + 8 + i64::from(d)) as usize, target);
        }
        assert_eq!(c[34..37], [0x48, 0x8b, 0x07]);
        assert_eq!(c[60..64], [0xc5, 0xf2, 0x59, 0xc9]);
        assert_eq!(c[64], 0x90);
        for r in [512, 768, 1024, 1280, 1536, 2048] {
            assert_eq!(shadow_res_code(r).unwrap().len(), SHADOW_RES.bytes.len());
        }
        assert_eq!(shadow_res_code(4096), None);
        assert_eq!(shadow_cascade_code(2).unwrap()[6..10], 2u32.to_le_bytes());
        assert_eq!(shadow_cascade_code(4), None);
        assert_eq!(low_volumetric_code().len(), VOLUMETRIC_RES.bytes.len());
        assert_eq!(tree_tess_off_code().len(), TREE_TESS_CALL.bytes.len());
        assert_eq!(shadow_dist_min_code().len(), SHADOW_DIST_EXT.bytes.len());
    }
}
