import argparse
import sys
from pathlib import Path

from catalog_generator.run import run


def main():
    parser = argparse.ArgumentParser(description="Generate the ARIA per-lane catalogs from the catalog source.")
    parser.add_argument("--check", action="store_true", help="write nothing; exit 1 if a generated file is stale")
    code, lines = run(Path(__file__).resolve().parent.parent, parser.parse_args().check)
    for line in lines:
        print(line, file=sys.stderr if code else sys.stdout)
    return code


if __name__ == "__main__":
    sys.exit(main())
