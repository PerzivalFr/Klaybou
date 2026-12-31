use std::fmt::Write;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let art = std::env::current_dir().unwrap().join("../art").canonicalize().unwrap();
    let mut code = String::from("pub static ART: &[(&str, &[u8])] = &[\n");
    for folder in ["sprites", "logo"] {
        let mut files: Vec<PathBuf> = std::fs::read_dir(art.join(folder)).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "png")).collect();
        files.sort();
        for file in files { writeln!(code, "({:?}, include_bytes!({:?})),", file.file_stem().unwrap().to_str().unwrap(), file.display().to_string()).unwrap(); }
        println!("cargo:rerun-if-changed={}", art.join(folder).display());
    }
    code.push_str("];\n");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    std::fs::write(out.join("art.rs"), code).unwrap();
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" { return; }
    let object = out.join("icon.o");
    std::fs::write(&object, resources(&std::fs::read(art.join("icon/klaybou.ico")).unwrap())).unwrap();
    println!("cargo:rustc-link-arg-bins={}", object.display());
}

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo><compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/></application></compatibility><application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings><longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware></windowsSettings></application><file name="bcryptprimitives.dll" loadFrom="%SystemRoot%\system32\bcryptprimitives.dll"/><file name="cryptbase.dll" loadFrom="%SystemRoot%\system32\cryptbase.dll"/><file name="cryptsp.dll" loadFrom="%SystemRoot%\system32\cryptsp.dll"/><file name="d2d1.dll" loadFrom="%SystemRoot%\system32\d2d1.dll"/><file name="d3d10warp.dll" loadFrom="%SystemRoot%\system32\d3d10warp.dll"/><file name="d3d11.dll" loadFrom="%SystemRoot%\system32\d3d11.dll"/><file name="dwmapi.dll" loadFrom="%SystemRoot%\system32\dwmapi.dll"/><file name="dwrite.dll" loadFrom="%SystemRoot%\system32\dwrite.dll"/><file name="dxcore.dll" loadFrom="%SystemRoot%\system32\dxcore.dll"/><file name="dxgi.dll" loadFrom="%SystemRoot%\system32\dxgi.dll"/><file name="msasn1.dll" loadFrom="%SystemRoot%\system32\msasn1.dll"/><file name="ntmarta.dll" loadFrom="%SystemRoot%\system32\ntmarta.dll"/><file name="profapi.dll" loadFrom="%SystemRoot%\system32\profapi.dll"/><file name="propsys.dll" loadFrom="%SystemRoot%\system32\propsys.dll"/><file name="sspicli.dll" loadFrom="%SystemRoot%\system32\sspicli.dll"/><file name="textshaping.dll" loadFrom="%SystemRoot%\system32\textshaping.dll"/><file name="umpdc.dll" loadFrom="%SystemRoot%\system32\umpdc.dll"/><file name="userenv.dll" loadFrom="%SystemRoot%\system32\userenv.dll"/><file name="uxtheme.dll" loadFrom="%SystemRoot%\system32\uxtheme.dll"/><file name="version.dll" loadFrom="%SystemRoot%\system32\version.dll"/><file name="winhttp.dll" loadFrom="%SystemRoot%\system32\winhttp.dll"/><file name="winmm.dll" loadFrom="%SystemRoot%\system32\winmm.dll"/><file name="wldp.dll" loadFrom="%SystemRoot%\system32\wldp.dll"/><file name="wtsapi32.dll" loadFrom="%SystemRoot%\system32\wtsapi32.dll"/></assembly>"#;

fn block(key: &str, value: &[u8], length: u16, text: bool, kids: &[Vec<u8>]) -> Vec<u8> {
    let mut b = vec![0, 0];
    b.extend(length.to_le_bytes());
    b.extend((text as u16).to_le_bytes());
    for unit in key.encode_utf16().chain([0]) { b.extend(unit.to_le_bytes()); }
    let pad = |b: &mut Vec<u8>| while b.len() % 4 > 0 { b.push(0); };
    pad(&mut b);
    b.extend(value);
    for kid in kids { pad(&mut b); b.extend(kid); }
    let size = (b.len() as u16).to_le_bytes();
    b[..2].copy_from_slice(&size);
    b
}

fn version() -> Vec<u8> {
    let own = std::env::var("CARGO_PKG_VERSION").unwrap();
    let parts: Vec<u16> = own.split('.').map(|p| p.parse().unwrap()).collect();
    let mut fixed: Vec<u8> = Vec::new();
    let (high, low) = ((parts[0] as u32) << 16 | parts[1] as u32, (parts[2] as u32) << 16);
    for v in [0xFEEF04BDu32, 0x10000, high, low, high, low, 0x3F, 0, 0x40004, 1, 0, 0, 0] { fixed.extend(v.to_le_bytes()); }
    let texts: Vec<Vec<u8>> = [("CompanyName", "Klaybou"), ("FileDescription", "Klaybou"), ("ProductName", "Klaybou"), ("FileVersion", own.as_str()), ("ProductVersion", own.as_str()), ("OriginalFilename", "Klaybou.exe")].iter().map(|(k, v)| {
        let wide: Vec<u8> = v.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
        block(k, &wide, wide.len() as u16 / 2, true, &[])
    }).collect();
    let strings = block("StringFileInfo", &[], 0, true, &[block("040904B0", &[], 0, true, &texts)]);
    let tongues = block("VarFileInfo", &[], 0, true, &[block("Translation", &[9, 4, 0xB0, 4], 4, false, &[])]);
    block("VS_VERSION_INFO", &fixed, fixed.len() as u16, false, &[strings, tongues])
}

fn resources(ico: &[u8]) -> Vec<u8> {
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let mut group = ico[..6].to_vec();
    let mut icons = Vec::new();
    for i in 0..count {
        let entry = &ico[6 + i * 16..22 + i * 16];
        let number = |at: usize| u32::from_le_bytes(entry[at..at + 4].try_into().unwrap()) as usize;
        group.extend(&entry[..12]);
        group.extend((i as u16 + 1).to_le_bytes());
        icons.push((i as u32 + 1, ico[number(12)..number(12) + number(8)].to_vec()));
    }
    let types: Vec<(u32, Vec<(u32, Vec<u8>)>)> = vec![(3, icons), (14, vec![(1, group)]), (16, vec![(1, version())]), (24, vec![(1, MANIFEST.as_bytes().to_vec())])];
    let leaves: usize = types.iter().map(|t| t.1.len()).sum();
    let names = 16 + 8 * types.len();
    let tongues = names + types.iter().map(|t| 16 + 8 * t.1.len()).sum::<usize>();
    let entries = tongues + 24 * leaves;
    let mut data_at = entries + 16 * leaves;
    let head = |n: usize| { let mut h = vec![0u8; 14]; h.extend((n as u16).to_le_bytes()); h };
    let (mut one, mut two, mut three, mut four, mut data, mut moves) = (head(types.len()), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (kind, all) in &types {
        one.extend(kind.to_le_bytes());
        one.extend(((names + two.len()) as u32 | 1 << 31).to_le_bytes());
        two.extend(head(all.len()));
        for (id, bytes) in all {
            two.extend(id.to_le_bytes());
            two.extend(((tongues + three.len()) as u32 | 1 << 31).to_le_bytes());
            three.extend(head(1));
            three.extend(1033u32.to_le_bytes());
            three.extend(((entries + four.len()) as u32).to_le_bytes());
            moves.push((entries + four.len()) as u32);
            for v in [data_at as u32, bytes.len() as u32, 0, 0] { four.extend(v.to_le_bytes()); }
            data.extend(bytes);
            while data.len() % 8 > 0 { data.push(0); }
            data_at = entries + 16 * leaves + data.len();
        }
    }
    let section = [one, two, three, four, data].concat();
    let (raw_at, moves_at) = (60usize, 60 + section.len());
    let symbols_at = moves_at + moves.len() * 10;
    let mut o = Vec::new();
    o.extend(0x8664u16.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend([0u8; 4]);
    o.extend((symbols_at as u32).to_le_bytes());
    o.extend(1u32.to_le_bytes());
    o.extend([0u8; 4]);
    o.extend(b".rsrc\0\0\0");
    o.extend([0u8; 8]);
    for v in [section.len(), raw_at, moves_at, 0] { o.extend((v as u32).to_le_bytes()); }
    o.extend((moves.len() as u16).to_le_bytes());
    o.extend([0u8; 2]);
    o.extend(0x40300040u32.to_le_bytes());
    o.extend(&section);
    for at in moves { o.extend(at.to_le_bytes()); o.extend(0u32.to_le_bytes()); o.extend(3u16.to_le_bytes()); }
    o.extend(b".rsrc\0\0\0");
    o.extend(0u32.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(0u16.to_le_bytes());
    o.extend([3, 0]);
    o.extend(4u32.to_le_bytes());
    o
}
