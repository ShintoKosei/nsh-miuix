#!/usr/bin/env python3
"""Unit tests for `scripts/macos_linux_tools.py`."""

from __future__ import annotations

import os
import plistlib
import stat
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from PIL import Image

sys.dont_write_bytecode = True
SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

import macos_linux_tools as tools  # noqa: E402


def _make_valid_icns() -> bytes:
    """Build a minimal valid big-endian ICNS payload containing a real 16x16 PNG chunk."""
    with tempfile.TemporaryDirectory() as tmp:
        png_path = Path(tmp) / "icon.png"
        Image.new("RGBA", (16, 16), (30, 120, 240, 255)).save(png_path, format="PNG")
        png_bytes = png_path.read_bytes()
    chunk = b"icp4" + struct.pack(">I", 8 + len(png_bytes)) + png_bytes
    return b"icns" + struct.pack(">I", 8 + len(chunk)) + chunk


def _build_synthetic_macho64(
    *,
    cputype: int = tools.CPU_TYPE_ARM64,
    platform: int = tools.PLATFORM_MACOS,
    minos: tuple[int, int, int] = (14, 0, 0),
    include_build_version: bool = True,
    include_code_signature: bool = True,
    superblob_magic: int = tools.CSMAGIC_EMBEDDED_SIGNATURE,
    include_code_directory: bool = True,
) -> bytes:
    """Construct a synthetic 64-bit little-endian Mach-O binary with load commands and SuperBlob."""
    load_cmds: list[bytes] = []

    if include_build_version:
        minos_packed = ((minos[0] & 0xFFFF) << 16) | ((minos[1] & 0xFF) << 8) | (minos[2] & 0xFF)
        sdk_packed = (15 << 16) | (0 << 8)
        load_cmds.append(
            struct.pack(
                "<IIIIII",
                tools.LC_BUILD_VERSION,
                24,
                platform,
                minos_packed,
                sdk_packed,
                0,
            )
        )

    sig_payload = b""
    sig_cmd_placeholder_index: int | None = None
    if include_code_signature:
        inner_blobs: list[tuple[int, bytes]] = []
        if include_code_directory:
            cd_body = b"\x00" * 32
            cd_blob = struct.pack(">II", tools.CSMAGIC_CODEDIRECTORY, 8 + len(cd_body)) + cd_body
            inner_blobs.append((0, cd_blob))
        # Add a second blob (e.g., entitlements 0xFADE7171) to exercise multi-entry SuperBlob iteration.
        ent_body = b"<plist/>"
        ent_blob = struct.pack(">II", 0xFADE7171, 8 + len(ent_body)) + ent_body
        inner_blobs.append((5, ent_blob))

        header_and_index_size = 12 + len(inner_blobs) * 8
        total_sb_size = header_and_index_size + sum(len(blob) for _, blob in inner_blobs)
        sb_parts = [struct.pack(">III", superblob_magic, total_sb_size, len(inner_blobs))]
        cursor = header_and_index_size
        for slot_type, blob in inner_blobs:
            sb_parts.append(struct.pack(">II", slot_type, cursor))
            cursor += len(blob)
        for _, blob in inner_blobs:
            sb_parts.append(blob)
        sig_payload = b"".join(sb_parts)

        sig_cmd_placeholder_index = len(load_cmds)
        load_cmds.append(b"\x00" * 16)

    sizeofcmds = sum(len(c) for c in load_cmds)
    dataoff = 32 + sizeofcmds + 16  # 16 bytes of dummy body before signature blob

    if sig_cmd_placeholder_index is not None:
        load_cmds[sig_cmd_placeholder_index] = struct.pack(
            "<IIII",
            tools.LC_CODE_SIGNATURE,
            16,
            dataoff,
            len(sig_payload),
        )

    header = struct.pack(
        "<IIIIIIII",
        tools.MH_MAGIC_64,
        cputype,
        0,
        2,  # MH_EXECUTE
        len(load_cmds),
        sizeofcmds,
        0,
        0,
    )
    return header + b"".join(load_cmds) + (b"\x90" * 16) + sig_payload


def _build_synthetic_dmg(magic: bytes = tools.DMG_KOLY_MAGIC, prefix_bytes: int = 1024) -> bytes:
    trailer = magic + (b"\x00" * (512 - len(magic)))
    return (b"HFS+" * (prefix_bytes // 4)) + trailer


def _create_app_bundle(
    root: Path,
    *,
    exe_name: str = "NSHMiuixGallery",
    bundle_id: str = "dev.nshmiuix.gallery",
    min_os: str = "14.0",
    exe_bytes: bytes | None = None,
    icns_bytes: bytes | None = None,
    nested_fonts: bool = True,
    with_pkginfo: bool = False,
    with_code_resources: bool = False,
) -> Path:
    app = root / "NSH Miuix Gallery.app"
    contents = app / "Contents"
    macos_dir = contents / "MacOS"
    res_dir = contents / "Resources"
    nsh_dir = res_dir / "nsh"
    assets_dir = nsh_dir / "assets" / "@nsh-miuix" if nested_fonts else nsh_dir / "assets"

    macos_dir.mkdir(parents=True, exist_ok=True)
    assets_dir.mkdir(parents=True, exist_ok=True)

    plist_data = {
        "CFBundleIdentifier": bundle_id,
        "CFBundleExecutable": exe_name,
        "CFBundleName": "NSH Miuix Gallery",
        "CFBundleShortVersionString": "0.3.0",
        "LSMinimumSystemVersion": min_os,
    }
    with (contents / "Info.plist").open("wb") as fp:
        plistlib.dump(plist_data, fp, fmt=plistlib.FMT_XML)

    (macos_dir / exe_name).write_bytes(
        exe_bytes if exe_bytes is not None else _build_synthetic_macho64()
    )
    (res_dir / "AppIcon.icns").write_bytes(
        icns_bytes if icns_bytes is not None else _make_valid_icns()
    )
    (nsh_dir / "bundle.nshc").write_bytes(b"NSHC-BYTECODE")
    (assets_dir / "MiSans-Regular.woff2").write_bytes(b"wOF2-FONT-DATA")

    if with_pkginfo:
        (contents / "PkgInfo").write_bytes(b"APPL????")

    if with_code_resources:
        sig_dir = contents / "_CodeSignature"
        sig_dir.mkdir(parents=True, exist_ok=True)
        with (sig_dir / "CodeResources").open("wb") as fp:
            plistlib.dump({"files": {}, "files2": {}, "rules": {}, "rules2": {}}, fp, fmt=plistlib.FMT_XML)

    return app


class TestShims(unittest.TestCase):
    def test_install_shims_and_sips_resize_height_width_rgba(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_str:
            tmp = Path(tmp_str)
            bin_dir = tmp / "shims"
            sips_path, iconutil_path = tools.install_shims(bin_dir)

            self.assertTrue(sips_path.is_file())
            self.assertTrue(iconutil_path.is_file())
            for shim in (sips_path, iconutil_path):
                raw = shim.read_bytes()
                self.assertTrue(raw.startswith(b"#!/usr/bin/env python3\n"))
                self.assertNotIn(b"\r\n", raw)
                if os.name != "nt":
                    self.assertEqual(shim.stat().st_mode & 0o777, 0o755)

            src = tmp / "source.png"
            dst = tmp / "out" / "resized.png"
            Image.new("RGB", (256, 256), (12, 34, 56)).save(src, format="PNG")

            # `-z <H> <W>` must map to Pillow size (W, H) = (128, 64).
            proc = subprocess.run(
                [sys.executable, str(sips_path), "-s", "format", "png", "-z", "64", "128", str(src), "--out", str(dst)],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(proc.returncode, 0, msg=proc.stderr)
            self.assertTrue(dst.is_file())
            with Image.open(dst) as img:
                self.assertEqual(img.format, "PNG")
                self.assertEqual(img.mode, "RGBA")
                self.assertEqual(img.size, (128, 64))

    def test_iconutil_packs_all_ten_icns_chunks(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_str:
            tmp = Path(tmp_str)
            bin_dir = tmp / "shims"
            sips_path, iconutil_path = tools.install_shims(bin_dir)

            src = tmp / "icon.png"
            Image.new("RGBA", (1024, 1024), (200, 50, 80, 255)).save(src, format="PNG")

            iconset = tmp / "AppIcon.iconset"
            iconset.mkdir()
            for size in (16, 32, 128, 256, 512):
                for scale, suffix in ((1, ""), (2, "@2x")):
                    px = str(size * scale)
                    out_png = iconset / f"icon_{size}x{size}{suffix}.png"
                    proc = subprocess.run(
                        [
                            sys.executable,
                            str(sips_path),
                            "-s",
                            "format",
                            "png",
                            "-z",
                            px,
                            px,
                            str(src),
                            "--out",
                            str(out_png),
                        ],
                        capture_output=True,
                        text=True,
                        check=False,
                    )
                    self.assertEqual(proc.returncode, 0, msg=proc.stderr)

            icns_out = tmp / "AppIcon.icns"
            proc = subprocess.run(
                [sys.executable, str(iconutil_path), "-c", "icns", str(iconset), "-o", str(icns_out)],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(proc.returncode, 0, msg=proc.stderr)

            data = icns_out.read_bytes()
            self.assertEqual(data[:4], b"icns")
            declared_total = struct.unpack(">I", data[4:8])[0]
            self.assertEqual(declared_total, len(data))

            found_types: list[bytes] = []
            offset = 8
            while offset < len(data):
                ostype = data[offset : offset + 4]
                chunk_len = struct.unpack(">I", data[offset + 4 : offset + 8])[0]
                payload = data[offset + 8 : offset + chunk_len]
                self.assertTrue(payload.startswith(tools.PNG_SIGNATURE), msg=f"Bad PNG in {ostype!r}")
                found_types.append(ostype)
                offset += chunk_len

            self.assertEqual(offset, len(data))
            expected_types = [ostype for _, ostype in tools.ICONSET_CHUNKS]
            self.assertEqual(found_types, expected_types)

    def test_iconutil_rejects_empty_iconset_or_bad_format(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_str:
            tmp = Path(tmp_str)
            _, iconutil_path = tools.install_shims(tmp / "shims")
            empty_dir = tmp / "Empty.iconset"
            empty_dir.mkdir()
            out = tmp / "out.icns"

            bad_fmt = subprocess.run(
                [sys.executable, str(iconutil_path), "-c", "png", str(empty_dir), "-o", str(out)],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(bad_fmt.returncode, 0)

            empty_res = subprocess.run(
                [sys.executable, str(iconutil_path), "-c", "icns", str(empty_dir), "-o", str(out)],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(empty_res.returncode, 0)


class TestPrepareBundle(unittest.TestCase):
    def test_prepare_bundle_writes_pkginfo_and_sets_mode(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_str:
            tmp = Path(tmp_str)
            app = _create_app_bundle(tmp, nested_fonts=True, with_pkginfo=False)
            exe = app / "Contents" / "MacOS" / "NSHMiuixGallery"
            if os.name != "nt":
                os.chmod(exe, 0o644)

            summary = tools.prepare_bundle(app)
            self.assertEqual(summary["bundle_id"], "dev.nshmiuix.gallery")
            self.assertEqual(summary["executable"], "NSHMiuixGallery")
            self.assertEqual(summary["min_os"], "14.0")
            self.assertEqual(summary["misans_count"], 1)

            pkginfo = app / "Contents" / "PkgInfo"
            self.assertEqual(pkginfo.read_bytes(), b"APPL????")
            if os.name != "nt":
                self.assertEqual(exe.stat().st_mode & 0o777, 0o755)

            # Preserves existing PkgInfo when already present.
            pkginfo.write_bytes(b"APPLTEST")
            tools.prepare_bundle(app)
            self.assertEqual(pkginfo.read_bytes(), b"APPLTEST")

    def test_prepare_bundle_accepts_direct_assets_layout(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_str:
            app = _create_app_bundle(Path(tmp_str), nested_fonts=False)
            summary = tools.prepare_bundle(app)
            self.assertEqual(summary["misans_count"], 1)

    def test_prepare_bundle_rejects_symlink_executable_without_dereferencing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_str:
            tmp = Path(tmp_str)
            app = _create_app_bundle(tmp)
            exe = app / "Contents" / "MacOS" / "NSHMiuixGallery"
            outside = tmp / "outside_target"
            outside.write_bytes(b"secret")
            if os.name != "nt":
                os.chmod(outside, 0o600)

            exe.unlink()
            symlink_created = False
            try:
                os.symlink(outside, exe)
                symlink_created = True
            except OSError:
                # Windows without Developer Mode / symlink privilege: test rejection via mock below.
                exe.write_bytes(b"dummy")

            if symlink_created:
                with self.assertRaisesRegex(ValueError, "symlink"):
                    tools.prepare_bundle(app)
                if os.name != "nt":
                    self.assertEqual(stat.S_IMODE(outside.stat().st_mode), 0o600)
            else:
                with mock.patch.object(Path, "is_symlink", autospec=True) as mocked_is_symlink:
                    mocked_is_symlink.side_effect = lambda self: self == exe
                    with mock.patch("os.chmod") as mocked_chmod:
                        with self.assertRaisesRegex(ValueError, "symlink"):
                            tools.prepare_bundle(app)
                        mocked_chmod.assert_not_called()

    def test_prepare_bundle_validation_failures(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_str:
            tmp = Path(tmp_str)

            # Wrong LSMinimumSystemVersion
            bad_min = _create_app_bundle(tmp / "case_min", min_os="13.0")
            with self.assertRaisesRegex(ValueError, "LSMinimumSystemVersion"):
                tools.prepare_bundle(bad_min)

            # Bad AppIcon.icns magic
            bad_icns = _create_app_bundle(tmp / "case_icns", icns_bytes=b"PNG!12345678")
            with self.assertRaisesRegex(ValueError, "AppIcon.icns"):
                tools.prepare_bundle(bad_icns)

            # Missing bundle.nshc
            missing_nshc = _create_app_bundle(tmp / "case_nshc")
            (missing_nshc / "Contents" / "Resources" / "nsh" / "bundle.nshc").unlink()
            with self.assertRaisesRegex(ValueError, "bundle.nshc"):
                tools.prepare_bundle(missing_nshc)

            # Missing MiSans-*.woff2
            missing_font = _create_app_bundle(tmp / "case_font")
            for p in (missing_font / "Contents" / "Resources" / "nsh" / "assets").rglob("MiSans-*.woff2"):
                p.unlink()
            with self.assertRaisesRegex(ValueError, "MiSans"):
                tools.prepare_bundle(missing_font)


class TestMachOAndVerifyRelease(unittest.TestCase):
    def test_verify_release_arm64_and_x86_64_success(self) -> None:
        cases = (
            ("arm64", tools.CPU_TYPE_ARM64),
            ("aarch64", tools.CPU_TYPE_ARM64),
            ("x86_64", tools.CPU_TYPE_X86_64),
        )
        with tempfile.TemporaryDirectory() as tmp_str:
            root = Path(tmp_str)
            for idx, (arch_arg, cputype) in enumerate(cases):
                case_dir = root / f"case_{idx}_{arch_arg}"
                macho = _build_synthetic_macho64(cputype=cputype, minos=(14, 0, 0))
                app = _create_app_bundle(
                    case_dir,
                    exe_bytes=macho,
                    with_pkginfo=True,
                    with_code_resources=True,
                )
                dmg = case_dir / f"nsh-miuix-v0.3.0-macos-{arch_arg}.dmg"
                dmg.write_bytes(_build_synthetic_dmg())

                with mock.patch("shutil.which", return_value=None):
                    res = tools.verify_release(app, dmg, arch=arch_arg, min_os="14.0")

                self.assertEqual(res["executable"], "NSHMiuixGallery")
                self.assertEqual(res["minos"], "14.0")
                self.assertEqual(res["code_signature_blobs"], 2)
                self.assertGreaterEqual(res["dmg_bytes"], 512)

    def test_verify_release_rejects_arch_and_minos_and_signature_errors(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_str:
            root = Path(tmp_str)
            dmg = root / "valid.dmg"
            dmg.write_bytes(_build_synthetic_dmg())

            # Wrong CPU arch
            arm_app = _create_app_bundle(
                root / "wrong_arch",
                exe_bytes=_build_synthetic_macho64(cputype=tools.CPU_TYPE_ARM64),
                with_code_resources=True,
            )
            with self.assertRaisesRegex(ValueError, "CPU type mismatch"):
                tools.verify_release(arm_app, dmg, arch="x86_64", min_os="14.0")

            # Wrong minos (15.0 instead of 14.0)
            wrong_minos_app = _create_app_bundle(
                root / "wrong_minos",
                exe_bytes=_build_synthetic_macho64(cputype=tools.CPU_TYPE_ARM64, minos=(15, 0, 0)),
                with_code_resources=True,
            )
            with self.assertRaisesRegex(ValueError, "minos mismatch"):
                tools.verify_release(wrong_minos_app, dmg, arch="arm64", min_os="14.0")

            # Wrong platform (iOS=2 instead of macOS=1)
            wrong_plat_app = _create_app_bundle(
                root / "wrong_platform",
                exe_bytes=_build_synthetic_macho64(cputype=tools.CPU_TYPE_ARM64, platform=2),
                with_code_resources=True,
            )
            with self.assertRaisesRegex(ValueError, "platform mismatch"):
                tools.verify_release(wrong_plat_app, dmg, arch="arm64", min_os="14.0")

            # Missing LC_CODE_SIGNATURE
            unsigned_app = _create_app_bundle(
                root / "unsigned",
                exe_bytes=_build_synthetic_macho64(include_code_signature=False),
                with_code_resources=True,
            )
            with self.assertRaisesRegex(ValueError, "LC_CODE_SIGNATURE"):
                tools.verify_release(unsigned_app, dmg, arch="arm64", min_os="14.0")

            # SuperBlob missing CodeDirectory
            no_cd_app = _create_app_bundle(
                root / "no_cd",
                exe_bytes=_build_synthetic_macho64(include_code_directory=False),
                with_code_resources=True,
            )
            with self.assertRaisesRegex(ValueError, "CodeDirectory"):
                tools.verify_release(no_cd_app, dmg, arch="arm64", min_os="14.0")

            # Bad SuperBlob magic
            bad_sb_app = _create_app_bundle(
                root / "bad_sb",
                exe_bytes=_build_synthetic_macho64(superblob_magic=0xDEADBEEF),
                with_code_resources=True,
            )
            with self.assertRaisesRegex(ValueError, "SuperBlob magic"):
                tools.verify_release(bad_sb_app, dmg, arch="arm64", min_os="14.0")

            # Missing CodeResources
            no_cr_app = _create_app_bundle(
                root / "no_cr",
                exe_bytes=_build_synthetic_macho64(),
                with_code_resources=False,
            )
            with self.assertRaisesRegex(ValueError, "CodeResources"):
                tools.verify_release(no_cr_app, dmg, arch="arm64", min_os="14.0")

    def test_verify_dmg_udif_checks_koly_trailer(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_str:
            root = Path(tmp_str)

            empty = root / "empty.dmg"
            empty.write_bytes(b"")
            with self.assertRaisesRegex(ValueError, "too small"):
                tools.verify_dmg_udif(empty)

            short = root / "short.dmg"
            short.write_bytes(b"koly" + b"\x00" * 100)
            with self.assertRaisesRegex(ValueError, "too small"):
                tools.verify_dmg_udif(short)

            bad_magic = root / "bad.dmg"
            bad_magic.write_bytes(_build_synthetic_dmg(magic=b"NOPE"))
            with self.assertRaisesRegex(ValueError, "koly"):
                tools.verify_dmg_udif(bad_magic)

            good = root / "good.dmg"
            good.write_bytes(_build_synthetic_dmg(magic=b"koly"))
            self.assertEqual(tools.verify_dmg_udif(good), 1536)

    def test_cli_entrypoints_end_to_end(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_str:
            root = Path(tmp_str)
            bin_dir = root / "bin"
            app = _create_app_bundle(
                root,
                exe_bytes=_build_synthetic_macho64(cputype=tools.CPU_TYPE_X86_64, minos=(14, 0, 0)),
                with_pkginfo=False,
                with_code_resources=True,
            )
            dmg = root / "release.dmg"
            dmg.write_bytes(_build_synthetic_dmg())

            self.assertEqual(tools.main(["install-shims", "--bin-dir", str(bin_dir)]), 0)
            self.assertEqual(tools.main(["prepare-bundle", "--app", str(app)]), 0)
            with mock.patch("shutil.which", return_value=None):
                self.assertEqual(
                    tools.main(
                        [
                            "verify-release",
                            "--app",
                            str(app),
                            "--dmg",
                            str(dmg),
                            "--arch",
                            "x86_64",
                            "--min-os",
                            "14.0",
                        ]
                    ),
                    0,
                )


if __name__ == "__main__":
    unittest.main(verbosity=2)
