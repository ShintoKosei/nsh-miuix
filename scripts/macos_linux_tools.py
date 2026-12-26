#!/usr/bin/env python3
"""Deterministic Linux cross-compilation & verification tools for macOS .app/.dmg releases.

Subcommands:
  - install-shims  Install executable `sips` and `iconutil` Python shims for `nsh package --target macos`.
  - prepare-bundle Validate an unsigned `.app` bundle, write `Contents/PkgInfo` if absent, and set 0755 safely.
  - verify-release Verify signed Mach-O headers/load commands, code signature metadata, and UDIF `koly` DMG.
"""

from __future__ import annotations

import argparse
import os
import plistlib
import shutil
import stat
import struct
import subprocess
import sys
from pathlib import Path
from typing import Any

MH_MAGIC_64 = 0xFEEDFACF
CPU_TYPE_X86_64 = 0x01000007
CPU_TYPE_ARM64 = 0x0100000C

LC_CODE_SIGNATURE = 0x1D
LC_BUILD_VERSION = 0x32
PLATFORM_MACOS = 1

CSMAGIC_EMBEDDED_SIGNATURE = 0xFADE0CC0
CSMAGIC_CODEDIRECTORY = 0xFADE0C02

PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
ICNS_MAGIC = b"icns"
DMG_KOLY_MAGIC = b"koly"
PKGINFO_APPL = b"APPL????"

ARCH_TO_CPUTYPE: dict[str, int] = {
    "arm64": CPU_TYPE_ARM64,
    "aarch64": CPU_TYPE_ARM64,
    "x86_64": CPU_TYPE_X86_64,
}

CPUTYPE_TO_NAME: dict[int, str] = {
    CPU_TYPE_ARM64: "arm64",
    CPU_TYPE_X86_64: "x86_64",
}

ICONSET_CHUNKS: tuple[tuple[str, bytes], ...] = (
    ("icon_16x16.png", b"icp4"),
    ("icon_16x16@2x.png", b"ic11"),
    ("icon_32x32.png", b"icp5"),
    ("icon_32x32@2x.png", b"ic12"),
    ("icon_128x128.png", b"ic07"),
    ("icon_128x128@2x.png", b"ic13"),
    ("icon_256x256.png", b"ic08"),
    ("icon_256x256@2x.png", b"ic14"),
    ("icon_512x512.png", b"ic09"),
    ("icon_512x512@2x.png", b"ic10"),
)

SIPS_SHIM_SOURCE = """#!/usr/bin/env python3
\"\"\"Linux `sips` shim supporting `-s format png -z <H> <W> <src> --out <dst>` via Pillow.\"\"\"

from __future__ import annotations

import sys
from pathlib import Path

from PIL import Image

FORMAT_MAP = {
    "png": "PNG",
    "jpeg": "JPEG",
    "jpg": "JPEG",
    "tiff": "TIFF",
    "tif": "TIFF",
    "bmp": "BMP",
    "webp": "WEBP",
}


def main(argv: list[str]) -> int:
    out_format = "PNG"
    target_height: int | None = None
    target_width: int | None = None
    max_side: int | None = None
    out_path: str | None = None
    positional: list[str] = []

    i = 0
    while i < len(argv):
        arg = argv[i]
        if arg in ("-s", "--setProperty"):
            if i + 2 >= len(argv):
                print(f"sips shim: {arg} requires <property> <value>", file=sys.stderr)
                return 2
            prop = argv[i + 1].lower()
            val = argv[i + 2].lower()
            if prop == "format":
                if val not in FORMAT_MAP:
                    print(f"sips shim: unsupported output format {val!r}", file=sys.stderr)
                    return 2
                out_format = FORMAT_MAP[val]
            i += 3
        elif arg in ("-z", "--resampleHeightWidth"):
            if i + 2 >= len(argv):
                print(f"sips shim: {arg} requires <height> <width>", file=sys.stderr)
                return 2
            try:
                target_height = int(argv[i + 1])
                target_width = int(argv[i + 2])
            except ValueError as exc:
                print(f"sips shim: invalid -z dimensions: {exc}", file=sys.stderr)
                return 2
            if target_height <= 0 or target_width <= 0:
                print("sips shim: -z dimensions must be positive integers", file=sys.stderr)
                return 2
            i += 3
        elif arg in ("-Z", "--resampleHeightWidthMax"):
            if i + 1 >= len(argv):
                print(f"sips shim: {arg} requires <pixels>", file=sys.stderr)
                return 2
            try:
                max_side = int(argv[i + 1])
            except ValueError as exc:
                print(f"sips shim: invalid -Z size: {exc}", file=sys.stderr)
                return 2
            if max_side <= 0:
                print("sips shim: -Z size must be a positive integer", file=sys.stderr)
                return 2
            i += 2
        elif arg in ("--out", "-o"):
            if i + 1 >= len(argv):
                print(f"sips shim: {arg} requires a destination path", file=sys.stderr)
                return 2
            out_path = argv[i + 1]
            i += 2
        elif arg.startswith("-"):
            print(f"sips shim: unsupported option {arg!r}", file=sys.stderr)
            return 2
        else:
            positional.append(arg)
            i += 1

    if len(positional) != 1:
        print(f"sips shim: expected exactly 1 source image path, got {len(positional)}", file=sys.stderr)
        return 2

    src = Path(positional[0])
    if not src.is_file():
        print(f"sips shim: source image not found: {src}", file=sys.stderr)
        return 1

    dst = Path(out_path) if out_path else src
    dst.parent.mkdir(parents=True, exist_ok=True)

    resampling_enum = getattr(Image, "Resampling", Image)
    lanczos = getattr(resampling_enum, "LANCZOS")

    with Image.open(src) as img:
        rgba = img.convert("RGBA")
        if target_height is not None and target_width is not None:
            rgba = rgba.resize((target_width, target_height), lanczos)
        elif max_side is not None:
            w, h = rgba.size
            scale = max_side / float(max(w, h))
            new_w = max(1, int(round(w * scale)))
            new_h = max(1, int(round(h * scale)))
            rgba = rgba.resize((new_w, new_h), lanczos)
        rgba.save(dst, format=out_format)

    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
"""

ICONUTIL_SHIM_SOURCE = """#!/usr/bin/env python3
\"\"\"Linux `iconutil` shim supporting `-c icns <iconset_dir> -o <out.icns>`.\"\"\"

from __future__ import annotations

import struct
import sys
from pathlib import Path

PNG_SIGNATURE = b"\\x89PNG\\r\\n\\x1a\\n"
ICONSET_CHUNKS = (
    ("icon_16x16.png", b"icp4"),
    ("icon_16x16@2x.png", b"ic11"),
    ("icon_32x32.png", b"icp5"),
    ("icon_32x32@2x.png", b"ic12"),
    ("icon_128x128.png", b"ic07"),
    ("icon_128x128@2x.png", b"ic13"),
    ("icon_256x256.png", b"ic08"),
    ("icon_256x256@2x.png", b"ic14"),
    ("icon_512x512.png", b"ic09"),
    ("icon_512x512@2x.png", b"ic10"),
)


def main(argv: list[str]) -> int:
    convert_fmt: str | None = None
    out_path: str | None = None
    positional: list[str] = []

    i = 0
    while i < len(argv):
        arg = argv[i]
        if arg in ("-c", "--convert"):
            if i + 1 >= len(argv):
                print(f"iconutil shim: {arg} requires a format", file=sys.stderr)
                return 2
            convert_fmt = argv[i + 1].lower()
            i += 2
        elif arg in ("-o", "--output"):
            if i + 1 >= len(argv):
                print(f"iconutil shim: {arg} requires an output path", file=sys.stderr)
                return 2
            out_path = argv[i + 1]
            i += 2
        elif arg.startswith("-"):
            print(f"iconutil shim: unsupported option {arg!r}", file=sys.stderr)
            return 2
        else:
            positional.append(arg)
            i += 1

    if convert_fmt != "icns":
        print(f"iconutil shim: only `-c icns` is supported (got {convert_fmt!r})", file=sys.stderr)
        return 2

    if len(positional) != 1:
        print(f"iconutil shim: expected exactly 1 iconset directory, got {len(positional)}", file=sys.stderr)
        return 2

    iconset_dir = Path(positional[0])
    if not iconset_dir.is_dir():
        print(f"iconutil shim: iconset directory not found: {iconset_dir}", file=sys.stderr)
        return 1

    dst = Path(out_path) if out_path else iconset_dir.with_suffix(".icns")
    chunks: list[bytes] = []
    for filename, ostype in ICONSET_CHUNKS:
        png_path = iconset_dir / filename
        if not png_path.is_file():
            continue
        payload = png_path.read_bytes()
        if not payload.startswith(PNG_SIGNATURE):
            print(f"iconutil shim: {png_path} is not a valid PNG file", file=sys.stderr)
            return 1
        chunks.append(ostype + struct.pack(">I", 8 + len(payload)) + payload)

    if not chunks:
        print(f"iconutil shim: no recognized icon_*.png files found in {iconset_dir}", file=sys.stderr)
        return 1

    body = b"".join(chunks)
    total_len = 8 + len(body)
    icns_data = b"icns" + struct.pack(">I", total_len) + body

    dst.parent.mkdir(parents=True, exist_ok=True)
    dst.write_bytes(icns_data)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
"""


def _write_lf_executable(path: Path, content: str) -> None:
    with path.open("w", encoding="utf-8", newline="\n") as fp:
        fp.write(content)
    os.chmod(path, 0o755)


def install_shims(bin_dir: Path) -> tuple[Path, Path]:
    """Write executable `sips` and `iconutil` shims into `bin_dir`."""
    bin_dir.mkdir(parents=True, exist_ok=True)
    sips_path = bin_dir / "sips"
    iconutil_path = bin_dir / "iconutil"
    _write_lf_executable(sips_path, SIPS_SHIM_SOURCE)
    _write_lf_executable(iconutil_path, ICONUTIL_SHIM_SOURCE)
    print(f"Installed macOS icon shims: {sips_path}, {iconutil_path}")
    return sips_path, iconutil_path


def _load_info_plist(app_path: Path) -> dict[str, Any]:
    plist_path = app_path / "Contents" / "Info.plist"
    if not plist_path.is_file():
        raise ValueError(f"Missing Info.plist: {plist_path}")
    with plist_path.open("rb") as fp:
        data = plistlib.load(fp)
    if not isinstance(data, dict):
        raise ValueError(f"Info.plist root must be a dictionary: {plist_path}")
    return data


def _validate_executable_name(exe_name: Any) -> str:
    if not isinstance(exe_name, str) or not exe_name.strip():
        raise ValueError("Info.plist missing non-empty CFBundleExecutable")
    if "/" in exe_name or "\\" in exe_name or exe_name in (".", ".."):
        raise ValueError(f"Unsafe CFBundleExecutable value: {exe_name!r}")
    return exe_name


def _chmod_regular_file_no_follow(path: Path, mode: int) -> None:
    """Apply POSIX mode `mode` to a regular file without dereferencing symlinks."""
    if path.is_symlink():
        raise ValueError(f"Refusing to chmod symlink executable: {path}")
    if not path.exists():
        raise ValueError(f"Executable not found: {path}")

    if os.name != "nt" and hasattr(os, "O_NOFOLLOW"):
        fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
        try:
            st = os.fstat(fd)
            if not stat.S_ISREG(st.st_mode):
                raise ValueError(f"Executable is not a regular file: {path}")
            if st.st_size <= 0:
                raise ValueError(f"Executable is empty: {path}")
            os.fchmod(fd, mode)
        finally:
            os.close(fd)
    else:
        st = path.lstat()
        if stat.S_ISLNK(st.st_mode):
            raise ValueError(f"Refusing to chmod symlink executable: {path}")
        if not stat.S_ISREG(st.st_mode):
            raise ValueError(f"Executable is not a regular file: {path}")
        if st.st_size <= 0:
            raise ValueError(f"Executable is empty: {path}")
        os.chmod(path, mode)


def prepare_bundle(app_path: Path, min_os: str = "14.0") -> dict[str, Any]:
    """Validate an assembled macOS `.app`, ensure `PkgInfo`, and set executable 0755."""
    if not app_path.is_dir():
        raise ValueError(f"App bundle directory not found: {app_path}")

    info = _load_info_plist(app_path)

    bundle_id = info.get("CFBundleIdentifier")
    if not isinstance(bundle_id, str) or not bundle_id.strip():
        raise ValueError("Info.plist missing non-empty CFBundleIdentifier")

    exe_name = _validate_executable_name(info.get("CFBundleExecutable"))

    ls_min = info.get("LSMinimumSystemVersion")
    if ls_min != min_os:
        raise ValueError(
            f"Info.plist LSMinimumSystemVersion mismatch: expected {min_os!r}, got {ls_min!r}"
        )

    icns_path = app_path / "Contents" / "Resources" / "AppIcon.icns"
    if not icns_path.is_file():
        raise ValueError(f"Missing AppIcon.icns: {icns_path}")
    icns_bytes = icns_path.read_bytes()
    if len(icns_bytes) < 8 or icns_bytes[:4] != ICNS_MAGIC:
        raise ValueError(f"Invalid AppIcon.icns magic in {icns_path}")
    declared_len = struct.unpack(">I", icns_bytes[4:8])[0]
    if declared_len != len(icns_bytes):
        raise ValueError(
            f"AppIcon.icns length mismatch: header={declared_len}, actual={len(icns_bytes)}"
        )

    bundle_nshc = app_path / "Contents" / "Resources" / "nsh" / "bundle.nshc"
    if not bundle_nshc.is_file() or bundle_nshc.stat().st_size <= 0:
        raise ValueError(f"Missing or empty bundle.nshc: {bundle_nshc}")

    assets_dir = app_path / "Contents" / "Resources" / "nsh" / "assets"
    if not assets_dir.is_dir():
        raise ValueError(f"Missing NSH assets directory: {assets_dir}")
    misans_fonts = sorted(
        p for p in assets_dir.rglob("MiSans-*.woff2") if p.is_file() and p.stat().st_size > 0
    )
    if not misans_fonts:
        raise ValueError(f"No non-empty MiSans-*.woff2 font assets found under {assets_dir}")

    pkginfo_path = app_path / "Contents" / "PkgInfo"
    if pkginfo_path.is_symlink():
        raise ValueError(f"Refusing symlink Contents/PkgInfo: {pkginfo_path}")
    if not pkginfo_path.exists():
        pkginfo_path.write_bytes(PKGINFO_APPL)

    exe_path = app_path / "Contents" / "MacOS" / exe_name
    _chmod_regular_file_no_follow(exe_path, 0o755)

    summary = {
        "bundle_id": bundle_id,
        "executable": exe_name,
        "min_os": ls_min,
        "icns_bytes": len(icns_bytes),
        "bundle_nshc_bytes": bundle_nshc.stat().st_size,
        "misans_count": len(misans_fonts),
    }
    print(
        f"Prepared bundle {app_path.name}: id={bundle_id}, exe={exe_name}, "
        f"min_os={ls_min}, icns={len(icns_bytes)}B, fonts={len(misans_fonts)}"
    )
    return summary


def _parse_major_minor(version: str) -> tuple[int, int]:
    parts = version.strip().split(".")
    if len(parts) < 2:
        raise ValueError(f"Expected major.minor version string, got {version!r}")
    return int(parts[0]), int(parts[1])


def _unpack_macho_version(packed: int) -> tuple[int, int, int]:
    major = (packed >> 16) & 0xFFFF
    minor = (packed >> 8) & 0xFF
    patch = packed & 0xFF
    return major, minor, patch


def parse_macho_64(data: bytes) -> dict[str, Any]:
    """Parse a 64-bit little-endian Mach-O binary for CPU type, LC_BUILD_VERSION, and LC_CODE_SIGNATURE."""
    if len(data) < 32:
        raise ValueError(f"Mach-O file too short ({len(data)} bytes < 32-byte header)")

    magic, cputype, cpusubtype, filetype, ncmds, sizeofcmds, flags, _reserved = struct.unpack_from(
        "<IIIIIIII", data, 0
    )
    if magic != MH_MAGIC_64:
        raise ValueError(
            f"Expected 64-bit little-endian Mach-O magic 0x{MH_MAGIC_64:08X}, got 0x{magic:08X}"
        )

    cmd_end = 32 + sizeofcmds
    if cmd_end > len(data):
        raise ValueError(
            f"Mach-O load commands extend past EOF (32 + {sizeofcmds} > {len(data)})"
        )

    build_version: dict[str, Any] | None = None
    code_signature: dict[str, Any] | None = None

    offset = 32
    for idx in range(ncmds):
        if offset + 8 > cmd_end:
            raise ValueError(f"Truncated Mach-O load command #{idx} at offset {offset}")
        cmd, cmdsize = struct.unpack_from("<II", data, offset)
        if cmdsize < 8 or offset + cmdsize > cmd_end:
            raise ValueError(
                f"Invalid Mach-O load command #{idx} size {cmdsize} at offset {offset}"
            )

        if cmd == LC_BUILD_VERSION:
            if cmdsize < 24:
                raise ValueError(f"LC_BUILD_VERSION command too short ({cmdsize} < 24)")
            _c, _cs, platform, minos_raw, sdk_raw, ntools = struct.unpack_from(
                "<IIIIII", data, offset
            )
            minos = _unpack_macho_version(minos_raw)
            sdk = _unpack_macho_version(sdk_raw)
            build_version = {
                "platform": platform,
                "minos": minos,
                "minos_str": f"{minos[0]}.{minos[1]}"
                if minos[2] == 0
                else f"{minos[0]}.{minos[1]}.{minos[2]}",
                "sdk": sdk,
                "ntools": ntools,
            }
        elif cmd == LC_CODE_SIGNATURE:
            if cmdsize < 16:
                raise ValueError(f"LC_CODE_SIGNATURE command too short ({cmdsize} < 16)")
            _c, _cs, dataoff, datasize = struct.unpack_from("<IIII", data, offset)
            if datasize < 12 or dataoff + datasize > len(data):
                raise ValueError(
                    f"LC_CODE_SIGNATURE bounds invalid (offset={dataoff}, size={datasize}, file={len(data)})"
                )
            sb_magic, sb_length, sb_count = struct.unpack_from(">III", data, dataoff)
            if sb_magic != CSMAGIC_EMBEDDED_SIGNATURE:
                raise ValueError(
                    f"Invalid code signature SuperBlob magic: expected 0x{CSMAGIC_EMBEDDED_SIGNATURE:08X}, "
                    f"got 0x{sb_magic:08X}"
                )
            if sb_length > datasize or 12 + sb_count * 8 > sb_length:
                raise ValueError(
                    f"Invalid code signature SuperBlob table (length={sb_length}, count={sb_count}, datasize={datasize})"
                )

            blob_magics: list[int] = []
            has_code_directory = False
            for blob_idx in range(sb_count):
                _blob_type, blob_offset = struct.unpack_from(
                    ">II", data, dataoff + 12 + blob_idx * 8
                )
                if blob_offset + 8 > sb_length:
                    raise ValueError(
                        f"Code signature blob #{blob_idx} offset {blob_offset} exceeds SuperBlob length {sb_length}"
                    )
                inner_magic, inner_length = struct.unpack_from(">II", data, dataoff + blob_offset)
                if inner_length < 8 or blob_offset + inner_length > sb_length:
                    raise ValueError(
                        f"Code signature blob #{blob_idx} length {inner_length} invalid at offset {blob_offset}"
                    )
                blob_magics.append(inner_magic)
                if inner_magic == CSMAGIC_CODEDIRECTORY:
                    has_code_directory = True

            code_signature = {
                "dataoff": dataoff,
                "datasize": datasize,
                "superblob_magic": sb_magic,
                "superblob_length": sb_length,
                "blob_count": sb_count,
                "blob_magics": blob_magics,
                "has_code_directory": has_code_directory,
            }

        offset += cmdsize

    return {
        "magic": magic,
        "cputype": cputype,
        "arch": CPUTYPE_TO_NAME.get(cputype, f"0x{cputype:08X}"),
        "cpusubtype": cpusubtype,
        "filetype": filetype,
        "ncmds": ncmds,
        "flags": flags,
        "build_version": build_version,
        "code_signature": code_signature,
    }


def verify_dmg_udif(dmg_path: Path) -> int:
    """Verify `<dmg_path>` is non-empty and its trailing 512-byte UDIF trailer starts with `koly`."""
    if not dmg_path.is_file():
        raise ValueError(f"DMG file not found: {dmg_path}")
    size = dmg_path.stat().st_size
    if size < 512:
        raise ValueError(f"DMG file too small for UDIF koly trailer ({size} bytes < 512): {dmg_path}")
    with dmg_path.open("rb") as fp:
        fp.seek(-512, os.SEEK_END)
        trailer = fp.read(512)
    if len(trailer) != 512 or trailer[:4] != DMG_KOLY_MAGIC:
        raise ValueError(
            f"DMG trailer does not start with UDIF magic b'koly' (got {trailer[:4]!r}): {dmg_path}"
        )
    return size


def _run_optional_llvm_objdump(exe_path: Path) -> None:
    objdump = shutil.which("llvm-objdump")
    if not objdump:
        return
    proc = subprocess.run(
        [objdump, "--macho", "--private-headers", str(exe_path)],
        capture_output=True,
        text=True,
        check=True,
    )
    interesting = (
        "MH_MAGIC_64",
        "cputype",
        "LC_BUILD_VERSION",
        "platform",
        "minos",
        "LC_CODE_SIGNATURE",
        "datasize",
    )
    summary_lines = [
        line.strip()
        for line in proc.stdout.splitlines()
        if any(token in line for token in interesting)
    ][:20]
    if summary_lines:
        print("llvm-objdump summary:")
        for line in summary_lines:
            print(f"  {line}")


def _run_optional_rcodesign_info(app_path: Path) -> None:
    rcodesign = shutil.which("rcodesign")
    if not rcodesign:
        return
    env = {k: v for k, v in os.environ.items() if k != "RCODESIGN_BIN"}
    proc = subprocess.run(
        [rcodesign, "print-signature-info", str(app_path)],
        capture_output=True,
        text=True,
        env=env,
        check=False,
    )
    if proc.returncode == 0:
        lines = [ln for ln in proc.stdout.splitlines() if ln.strip()][:25]
        if lines:
            print("rcodesign print-signature-info:")
            for line in lines:
                print(f"  {line}")
    else:
        err = (proc.stderr or proc.stdout or "").strip()
        unsupported_markers = (
            "unrecognized subcommand",
            "unexpected argument",
            "unknown flag",
            "wasn't expected",
        )
        if any(marker in err.lower() for marker in unsupported_markers):
            print(f"Note: skipping rcodesign print-signature-info (unsupported flag/subcommand): {err}")
        else:
            print(f"Warning: rcodesign print-signature-info exited {proc.returncode}: {err}")


def verify_release(app_path: Path, dmg_path: Path, arch: str, min_os: str = "14.0") -> dict[str, Any]:
    """Verify signed `.app` Mach-O binary, `CodeResources` plist, and UDIF `.dmg`."""
    arch_key = arch.strip().lower()
    if arch_key not in ARCH_TO_CPUTYPE:
        raise ValueError(f"Unsupported --arch {arch!r}; expected one of: arm64, aarch64, x86_64")
    expected_cputype = ARCH_TO_CPUTYPE[arch_key]
    expected_major, expected_minor = _parse_major_minor(min_os)

    if not app_path.is_dir():
        raise ValueError(f"Signed app bundle directory not found: {app_path}")

    info = _load_info_plist(app_path)
    exe_name = _validate_executable_name(info.get("CFBundleExecutable"))
    exe_path = app_path / "Contents" / "MacOS" / exe_name
    if exe_path.is_symlink() or not exe_path.is_file():
        raise ValueError(f"Missing regular Mach-O executable: {exe_path}")

    macho = parse_macho_64(exe_path.read_bytes())
    if macho["cputype"] != expected_cputype:
        raise ValueError(
            f"Mach-O CPU type mismatch: expected {arch_key} (0x{expected_cputype:08X}), "
            f"got {macho['arch']} (0x{macho['cputype']:08X})"
        )

    bv = macho["build_version"]
    if bv is None:
        raise ValueError(f"Mach-O missing LC_BUILD_VERSION load command: {exe_path}")
    if bv["platform"] != PLATFORM_MACOS:
        raise ValueError(
            f"Mach-O LC_BUILD_VERSION platform mismatch: expected {PLATFORM_MACOS} (macOS), got {bv['platform']}"
        )
    minos_major, minos_minor, _minos_patch = bv["minos"]
    if (minos_major, minos_minor) != (expected_major, expected_minor):
        raise ValueError(
            f"Mach-O LC_BUILD_VERSION minos mismatch: expected {expected_major}.{expected_minor}, "
            f"got {minos_major}.{minos_minor}"
        )

    cs = macho["code_signature"]
    if cs is None:
        raise ValueError(f"Mach-O missing LC_CODE_SIGNATURE load command: {exe_path}")
    if not cs["has_code_directory"]:
        raise ValueError(
            f"Mach-O LC_CODE_SIGNATURE SuperBlob lacks CodeDirectory (0x{CSMAGIC_CODEDIRECTORY:08X})"
        )

    _run_optional_llvm_objdump(exe_path)

    code_resources = app_path / "Contents" / "_CodeSignature" / "CodeResources"
    if not code_resources.is_file():
        raise ValueError(f"Missing Contents/_CodeSignature/CodeResources: {code_resources}")
    with code_resources.open("rb") as fp:
        cr_data = plistlib.load(fp)
    if not isinstance(cr_data, dict):
        raise ValueError(f"CodeResources plist root is not a dictionary: {code_resources}")

    _run_optional_rcodesign_info(app_path)

    dmg_size = verify_dmg_udif(dmg_path)

    result = {
        "executable": exe_name,
        "arch": macho["arch"],
        "minos": f"{minos_major}.{minos_minor}",
        "code_signature_blobs": cs["blob_count"],
        "dmg_bytes": dmg_size,
    }
    print(
        f"Verified macOS release: exe={exe_name}, arch={macho['arch']}, "
        f"minos={minos_major}.{minos_minor}, sig_blobs={cs['blob_count']}, "
        f"dmg={dmg_path.name} ({dmg_size} bytes, UDIF koly OK)"
    )
    return result


def build_arg_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="macOS Linux cross-compilation shims, bundle preparation, and release verification."
    )
    sub = parser.add_subparsers(dest="command", required=True)

    p_shims = sub.add_parser("install-shims", help="Install executable `sips` and `iconutil` shims.")
    p_shims.add_argument("--bin-dir", required=True, type=Path, help="Target bin directory for shims.")

    p_prep = sub.add_parser(
        "prepare-bundle", help="Validate unsigned .app bundle, write PkgInfo if absent, set 0755."
    )
    p_prep.add_argument("--app", required=True, type=Path, help="Path to .app bundle.")
    p_prep.add_argument("--min-os", default="14.0", help="Expected LSMinimumSystemVersion (default: 14.0).")

    p_verify = sub.add_parser(
        "verify-release", help="Verify signed .app Mach-O, CodeResources, and UDIF koly .dmg."
    )
    p_verify.add_argument("--app", required=True, type=Path, help="Path to signed .app bundle.")
    p_verify.add_argument("--dmg", required=True, type=Path, help="Path to packaged .dmg.")
    p_verify.add_argument("--arch", required=True, help="Expected Mach-O arch (arm64|aarch64|x86_64).")
    p_verify.add_argument("--min-os", default="14.0", help="Expected LC_BUILD_VERSION minos (default: 14.0).")

    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_arg_parser()
    args = parser.parse_args(argv)
    try:
        if args.command == "install-shims":
            install_shims(args.bin_dir)
        elif args.command == "prepare-bundle":
            prepare_bundle(args.app, min_os=args.min_os)
        elif args.command == "verify-release":
            verify_release(args.app, args.dmg, arch=args.arch, min_os=args.min_os)
        else:
            parser.error(f"Unknown command: {args.command}")
    except Exception as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
