"""Prepare local build inputs once. The application never downloads models."""
import gzip
import hashlib
import pathlib
import subprocess
import urllib.request

revision = "ded454fb883c967cbb970a866170ada4b7f85fc9"
source = pathlib.Path("vendor/tinyasr")
if not source.exists():
    subprocess.run(["git", "clone", "--filter=blob:none", "--no-checkout",
                    "https://github.com/dkaraush/tinyasr", str(source)], check=True)
    subprocess.run(["git", "sparse-checkout", "set", "src"], cwd=source, check=True)
    subprocess.run(["git", "checkout", revision], cwd=source, check=True)
if subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=source).decode().strip() != revision:
    raise RuntimeError("Unexpected tinyasr revision")

base = "https://huggingface.co/TelegramMessenger/TinyASR/resolve/72d3693c9cebc8e41cdcf687e4d3c7f7dab0c92e/models/"
pathlib.Path("models").mkdir(exist_ok=True)
for name, sha in {
    "en-fa.tzf":"026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411",
    "silero_vad.onnx":"4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
}.items():
    archive = pathlib.Path("models", name + ".gz")
    if not archive.exists():
        urllib.request.urlretrieve(base + archive.name, archive)
    data = archive.read_bytes()
    if hashlib.sha256(data).hexdigest() != sha:
        raise RuntimeError(f"Invalid file: {archive}")
    archive.with_suffix("").write_bytes(gzip.decompress(data))
