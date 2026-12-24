import subprocess
import sys
import tempfile
from pathlib import Path

binary = Path(sys.argv[1]).resolve()


def run(*args):
    return subprocess.check_output([binary, *args], cwd=work, text=True, timeout=10)


with tempfile.TemporaryDirectory() as work:
    import json
    sample = json.loads(run('json'))
    assert 0 <= sample['used_bytes'] <= sample['total_bytes']
    assert sample['total_bytes'] > 0 and sample['cpu_percent'] >= 0
