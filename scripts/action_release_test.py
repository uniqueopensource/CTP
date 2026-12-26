"""Exercise all five modes in the public 0.1.0 action archive with fake data only."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
ARCHIVE = Path(sys.argv[1]).resolve()
CTP = Path(sys.argv[2]).resolve()
digest = next(line.split()[0] for line in (ROOT / "reports/SHA256SUMS").read_text().splitlines()
              if line.split()[1] == "ctp-action.zip")
assert hashlib.sha256(ARCHIVE.read_bytes()).hexdigest() == digest
with TemporaryDirectory() as tmp:
    work = Path(tmp)
    script = work / "index.cjs"
    with ZipFile(ARCHIVE) as zipfile:
        script.write_bytes(zipfile.read("index.cjs"))
    assert script.read_bytes() == (ROOT / "packages/github-action/index.cjs").read_bytes()
    print("PASS published Action checksum and entry point")
    example = "fake@example.test"
    (work / "input.txt").write_text("INFO ready\n" * 70 + "ERROR contact " + example)
    (work / "clean.txt").write_text("A short local example.")
    summary, output = work / "summary", work / "output"
    settings = {k: v for k, v in os.environ.items()
                if not k.startswith(("INPUT_", "GITHUB_"))}
    settings.update(RUNNER_TEMP=tmp, CTP_HOME=str(work / "private"),
                    GITHUB_OUTPUT=str(output), GITHUB_STEP_SUMMARY=str(summary))

    def cli(*args):
        response = subprocess.run([str(CTP), *args], cwd=work, env=settings,
                                  capture_output=True, check=True, timeout=30)
        return response.stdout

    key = json.loads(cli("init", "--json"))["public_key"]
    proof = "sample.ctp.receipt.json"
    cli("pipe", "input.txt", "--policy", "ctp.toml", "--receipt", proof, "--quiet")
    assert example not in (work / proof).read_text()
    subprocess.run(["git", "init", "-q"], cwd=work, check=True)
    subprocess.run(["git", "add", proof], cwd=work, check=True)

    def run(mode, source="", code=0, fail=True):
        summary.write_text("")
        output.write_text("")
        env = dict(settings, INPUT_MODE=mode, INPUT_BINARY=str(CTP), INPUT_PATH=source)
        env["INPUT_PUBLIC-KEY"] = key
        env["INPUT_FAIL-ON-SECRET"] = str(fail).lower()
        result = subprocess.run(["node", str(script)], env=env, cwd=work,
                                capture_output=True, timeout=180)
        assert result.returncode == code, (mode, result.returncode)
        assert example.encode() not in result.stdout + result.stderr + summary.read_bytes()
        if code == 0 and mode in ("pack", "shield"):
            path = Path(output.read_text().strip().split("=", 1)[1]) / "1.ctp.json"
            doc = json.loads(path.read_bytes())
            assert example not in path.read_text() and "[[EMAIL_1]]" in doc["payload"]
            assert doc["stats"]["masked_count"] == 1 and "vault_ref" not in doc
            if mode == "pack":
                assert "@ref:" in doc["payload"]
        if mode == "bench":
            assert "json" in summary.read_text().lower()
        return summary.read_text()

    assert "Passed" in run("scan", "clean.txt")
    assert "Review needed" in run("scan", "input.txt", 2)
    print("PASS scan allowed clean text and blocked the fixture without logging it")
    for name in ("pack", "shield"):
        run(name, "input.txt", fail=False)
        print("PASS", name, "wrote a masked envelope")
    run("verify-receipt")
    data = json.loads((work / proof).read_text())
    data["masked_count"] += 1
    (work / proof).write_text(json.dumps(data))
    run("verify-receipt", code=1)
    print("PASS verify-receipt discovered the signed file and rejected changed metadata")
    run("bench")
    print("PASS bench produced a Markdown summary")
