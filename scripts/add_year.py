from datetime import datetime
import os
import sys
import subprocess

# declare paths
SRC_DIR = "src"

# validate arguments

num_arguments = len(sys.argv)

if num_arguments > 2:
    print("Usage:\n\t1. python scripts/add_year.py <year>\n\t2. python scripts/add_year.py")
    sys.exit(1)

current_year = datetime.now().year

if num_arguments == 2:
    try:
        year = int(sys.argv[1])
    except ValueError:
        print("<year> must be an integer")
        sys.exit(1)
else:
    year = current_year

if not 2015 <= year <= current_year:
    print(f"Advent of Code {year} does not exist. 2015 ≤ <year> ≤ {current_year}")
    sys.exit(1)

# declare year module

year_dir = os.path.join(SRC_DIR, f"advent_of_code_{year}")

if os.path.exists(year_dir):
    print(f"{year_dir} already exists")
    sys.exit(1)

print(f"Adding {year}")

# create year module and first day

sys.exit(subprocess.call([
    sys.executable, os.path.join("scripts", "add_day.py"), str(year), "1"
]))
