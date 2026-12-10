import json
from pathlib import Path


tests_dir = Path(__file__).resolve().parent
files = []
for path in (tests_dir / "hierarchy").glob("test_*.json"):
    number = path.stem[len("test_") :]
    if path.is_file() and number.isascii() and number.isdecimal():
        files.append((int(number), path))

tests = [
    json.loads(path.read_text(encoding="utf-8")) for _, path in sorted(files)
]
output = tests_dir.parent / "web_tests" / "hierarchy_tests.json"
output.write_text(json.dumps(tests, indent=4) + "\n", encoding="utf-8")
print(f"Aggregated {len(tests)} JSON files into {output}")
