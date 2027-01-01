"""Measures both packages on the same mails and writes bench/results/<date>-<cpu>.jsonl.

    python bench/drive.py --theirs PYTHON --ours PYTHON --oxmsg PYTHON --mails DIRECTORY

Each of the three is a Python interpreter with one package installed. `--out` names the file.
See docs/design/05-bench.md for the method.
"""

import argparse
import datetime
import json
import os
import pathlib
import platform
import re
import statistics
import subprocess
import sys
import time

HERE = pathlib.Path(__file__).resolve().parent
PROCESSES, REPEAT = 5, 3
#: Mails that both read and where the values differ on purpose: docs/COMPAT.md.
DIFFERENT = ("tst_unicode.msg",)


def machine():
    text = pathlib.Path("/proc/cpuinfo")
    cpu = platform.processor() or platform.machine()
    if text.exists():
        cpu = re.search(r"model name\s*: (.*)", text.read_text()).group(1)
    return {
        "cpu": cpu,
        "cores": os.cpu_count(),
        "os": f"{platform.system()} {platform.release()} {platform.machine()}",
        "python": platform.python_version(),
    }


def run(python, *arguments):
    """One process that reads; what it prints is JSON."""
    done = subprocess.run(
        [python, "-I", str(HERE / "read.py"), *map(str, arguments)],
        check=True,
        stdout=subprocess.PIPE,
    )
    return json.loads(done.stdout)


def rounds(pythons, mode, mails, names, processes=PROCESSES, repeat=REPEAT):
    """Every package several times, taking turns."""
    found = {name: [] for name in pythons}
    for _ in range(processes):
        for name, python in pythons.items():
            found[name].append(run(python, name, mode, mails, names, repeat))
    return found


def medians(processes):
    """The median per mail, for the mails that every process could read."""
    files = processes[0]["files"]
    return {
        name: statistics.median(p["files"][name]["us"] for p in processes) / 1e3
        for name in files
        if "us" in files[name]
    }


def check_equal(theirs, ours):
    for name, one in theirs["files"].items():
        two = ours["files"][name]
        both = "us" in one and "us" in two
        if both and one["digest"] != two["digest"] and not name.endswith(DIFFERENT):
            sys.exit(f"the packages read {name} differently")


def whole_process(python, package, mail):
    """Python starts, imports the package, reads one mail and ends; in milliseconds."""
    code = (
        f"import sys, {package} as p; m = p.openMsg(sys.argv[1]); "
        "m.subject, m.sender, m.date, m.body, m.htmlBody, m.attachments"
    )
    times = []
    for _ in range(PROCESSES * 2 + 1):
        started = time.perf_counter()
        subprocess.run([python, "-I", "-c", code, str(mail)], check=True)
        times.append((time.perf_counter() - started) * 1e3)
    return statistics.median(times[1:])


def summary(group, package, times):
    return {
        "kind": "group",
        "group": group,
        "package": package,
        "mails": len(times),
        "total_ms": round(sum(times), 4),
        "median_ms": round(statistics.median(times), 4),
        "largest_ms": round(max(times), 4),
    }


def main():
    parser = argparse.ArgumentParser()
    for name in ("theirs", "ours", "oxmsg", "mails"):
        parser.add_argument(f"--{name}", required=True)
    parser.add_argument("--out")
    options = parser.parse_args()
    mails = pathlib.Path(options.mails)
    names = HERE / "results" / "names.tmp"
    names.parent.mkdir(exist_ok=True)
    names.write_text("\n".join(sorted(p.name for p in mails.iterdir())), "utf-8")
    load = os.getloadavg()[0]

    pair = {"extract_msg": options.theirs, "mailslit": options.ours}
    full = rounds(pair, "full", mails, names)
    check_equal(full["extract_msg"][0], full["mailslit"][0])
    time_of = {name: medians(processes) for name, processes in full.items()}
    both = sorted(time_of["extract_msg"].keys() & time_of["mailslit"].keys())
    groups = {"all": both}
    for name in both:
        groups.setdefault(full["mailslit"][0]["files"][name]["group"], []).append(name)

    lines = [
        summary(group, package, [time_of[package][name] for name in members])
        for group, members in groups.items()
        for package in pair
    ]
    trio = {**pair, "oxmsg": options.oxmsg}
    basic = {name: medians(p) for name, p in rounds(trio, "basic", mails, names).items()}
    shared = sorted(set.intersection(*(set(times) for times in basic.values())))
    lines += [summary("text only", p, [basic[p][name] for name in shared]) for p in trio]

    writing = {
        "saving": rounds(pair, "save", mails, names),
        # A program is started for every mail on one side: one process is enough to see it.
        "PDF": rounds(pair, "pdf", mails, names, 1, 1),
    }
    check_equal(writing["saving"]["extract_msg"][0], writing["saving"]["mailslit"][0])
    for group, found in writing.items():
        times = {package: medians(processes) for package, processes in found.items()}
        members = sorted(set.intersection(*map(set, times.values())))
        lines += [summary(group, package, [times[package][n] for n in members]) for package in pair]
        lines += [
            {
                "kind": group,
                "mail": name,
                "theirs_ms": round(times["extract_msg"][name], 4),
                "ours_ms": round(times["mailslit"][name], 4),
            }
            for name in members
        ]

    wrapped = groups["HTML in RTF"]
    typical = sorted(wrapped, key=lambda name: time_of["extract_msg"][name])[len(wrapped) // 2]
    for package, python in pair.items():
        ms = whole_process(python, package, mails / typical)
        line = {"kind": "group", "group": "one mail from the start", "package": package, "mails": 1}
        lines.append({**line, "total_ms": round(ms, 3), "median_ms": round(ms, 3), "mail": typical})
        imported = statistics.median(p["import_ms"] for p in full[package])
        lines.append(
            {
                **line,
                "group": "import",
                "total_ms": round(imported, 3),
                "median_ms": round(imported, 3),
            }
        )
    for name in both:
        one, two = (round(time_of[package][name], 4) for package in pair)
        group = full["mailslit"][0]["files"][name]["group"]
        lines.append(
            {"kind": "mail", "mail": name, "group": group, "theirs_ms": one, "ours_ms": two}
        )
    refused = {
        package: sum("us" not in file for file in processes[0]["files"].values())
        for package, processes in full.items()
    }

    today = datetime.datetime.now(datetime.timezone.utc).date().isoformat()
    head = {**machine(), "date": today, "load1": round(load, 2), "processes": PROCESSES}
    head["versions"] = {name: processes[0]["version"] for name, processes in full.items()}
    head["versions"]["oxmsg"] = run(options.oxmsg, "oxmsg", "basic", mails, names, 1)["version"]
    head["refused"], head["mails"] = refused, len(full["mailslit"][0]["files"])
    slug = re.sub(r"[^a-z0-9]+", "-", head["cpu"].lower()).strip("-")
    out = pathlib.Path(options.out or HERE / "results" / f"{today}-{slug}.jsonl")
    with open(out, "w", encoding="utf-8") as target:
        for line in [{"kind": "machine", **head}, *lines]:
            target.write(json.dumps(line, ensure_ascii=False) + "\n")
    names.unlink()
    print(out)


if __name__ == "__main__":
    main()
