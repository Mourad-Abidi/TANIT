import os, sys, tempfile, unittest
sys.path.insert(0, os.path.dirname(__file__))
import version, manifest, stage_assets


class Version(unittest.TestCase):
    def test_stable(self):
        for t in ("vAlpha1.0", "vBravo1.0", "vAlpha1.0.1"):
            self.assertEqual(version.resolve(t)["stable"], "true", t)

    def test_unstable(self):
        for t in ("vAlpha1.5", "vAlpha2.0", "vBravo1.5", "vZulu4.5"):
            r = version.resolve(t)
            self.assertEqual((r["stable"], r["prerelease"]), ("false", "true"), t)

    def test_rejects(self):
        for t in ("v1.0.0-alpha", "Alpha1.0", "vAlpha1.2", "vAlpha0.0", "vAlpha2.0.1", "vstable", "vAlpha1.0-rc1", "vAlpha1.0 "):
            with self.assertRaises(ValueError, msg=t):
                version.resolve(t)

    def test_cargo_mapping(self):
        self.assertEqual(version.resolve("vAlpha1.0")["cargo_version"], "1.0.0-alpha")
        self.assertEqual(version.resolve("vAlpha1.5")["cargo_version"], "1.5.0-alpha")
        self.assertEqual(version.resolve("vAlpha1.0.1")["cargo_version"], "1.0.1-alpha")

    def test_numeric_strictly_increases_in_release_order(self):
        order = ["vAlpha1.0", "vAlpha1.0.1", "vAlpha1.5", "vAlpha2.0", "vAlpha4.5", "vBravo1.0", "vBravo1.5", "vCharlie1.0"]
        nums = [tuple(map(int, version.resolve(t)["numeric_version"].split("."))) for t in order]
        self.assertEqual(nums, sorted(nums))
        self.assertEqual(len(set(nums)), len(nums))


class Names(unittest.TestCase):
    V = "1.0.0-alpha"

    def test_renames(self):
        f = stage_assets.final_name
        self.assertEqual(f("tanit-1.0.0-alpha-windows-x64.msi", self.V), "tanit-windows-x86_64.msi")
        self.assertEqual(f("tanit-1.0.0-alpha-windows-x64-portable.zip", self.V), "tanit-windows-x86_64-portable.zip")
        self.assertEqual(f("tanit-1.0.0-alpha-windows-arm64-setup.exe", self.V), "tanit-windows-arm64.exe")
        self.assertEqual(f("tanit-1.0.0-alpha-macos-aarch64.dmg", self.V), "tanit-macos-arm64.dmg")
        self.assertEqual(f("tanit-1.0.0-alpha-linux-aarch64.pkg.tar.zst", self.V), "tanit-linux-arm64.pkg.tar.zst")
        self.assertEqual(f("tanit-cli-1.0.0-alpha-windows-x86.zip", self.V), "tanit-cli-windows-x86.zip")
        self.assertEqual(f("tanit-1.0.0-alpha-windows-policy-templates.zip", self.V), "tanit-windows-policy-templates.zip")

    def test_manifest_size_and_names(self):
        allnames = [n for t in manifest.MANIFEST for n in manifest.expected(t)]
        self.assertEqual(len(allnames), 35)
        self.assertEqual(len(set(allnames)), 35)
        self.assertIn("tanit-windows-x86-portable.zip", allnames)
        self.assertIn("tanit-linux-x86_64.pkg.tar.zst", allnames)
        self.assertIn("tanit-macos-universal.app.tar.gz", allnames)

    def test_stage_reports_missing(self):
        with tempfile.TemporaryDirectory() as s, tempfile.TemporaryDirectory() as d:
            open(os.path.join(s, "tanit-1.0.0-alpha-linux-armv7.tar.gz"), "w").write("x")
            sys.argv = ["x", "linux-armv7", self.V, s, d]
            self.assertEqual(stage_assets.main(), 1)  # deb missing
            self.assertTrue(os.path.exists(os.path.join(d, "tanit-linux-armv7.tar.gz")))
            open(os.path.join(s, "tanit-1.0.0-alpha-linux-armv7.deb"), "w").write("x")
            self.assertEqual(stage_assets.main(), 0)


if __name__ == "__main__":
    unittest.main()
