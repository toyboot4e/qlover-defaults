"""Moves the sources of `plugin.toml` to the newest commits of their default branches.

Usage: python3 scripts/bump.py [<source>...]

Without names, it moves all.
"""

import concurrent.futures
import re
import subprocess
import sys
import tomllib

from systems import ROOT

PLUGIN = ROOT / "plugin.toml"


def newest(url):
    """Returns the commit that the default branch of a repository is at."""
    command = ["git", "ls-remote", "--exit-code", "--", url, "HEAD"]
    return subprocess.run(command, check=True, capture_output=True, text=True).stdout.split()[0]


def bump(text, name, rev):
    """Returns the text of `plugin.toml` with a source at a commit, without the comment on the version of the old one."""
    pattern = rf'(^\[sources\.{re.escape(name)}\]\n(?:(?!\[).*\n)*?rev = )"[^"]*".*$'
    text, count = re.subn(pattern, rf'\g<1>"{rev}"', text, flags=re.MULTILINE)
    assert count == 1, f"no rev of {name}"
    return text


if __name__ == "__main__":
    text = PLUGIN.read_text(encoding="utf-8")
    sources = tomllib.loads(text)["sources"]
    names = sys.argv[1:] or list(sources)
    if unknown := [name for name in names if name not in sources]:
        sys.exit(f"no source {', '.join(unknown)}")
    with concurrent.futures.ThreadPoolExecutor() as pool:
        revs = list(pool.map(lambda name: newest(sources[name]["git"]), names))
    for name, rev in zip(names, revs):
        old = sources[name]["rev"]
        if rev == old:
            continue
        text = bump(text, name, rev)
        url = sources[name]["git"].removesuffix(".git")
        changes = f"  {url}/compare/{old}...{rev}" if url.startswith("https://github.com/") else ""
        print(f"{name}: {old[:9]} -> {rev[:9]}{changes}")
    PLUGIN.write_text(text, encoding="utf-8")
