#!/usr/bin/env python3
"""Stage and build the HTML-only paired example in a new directory."""
import argparse
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys

FIGURE = '''```plotters
calculation = "maths/harmonics.toml"
precision = 2
layout = "vertical"
caption = "Adjacent intervals and nearest piano keys for C2."
alt = "Two aligned panels show intervals and supplied MIDI numbers."
[x]
range = RANGE
tick-step = 1
label = "Partial number"
[[panel]]
title = "A  Interval to the next partial"
type = "line-points"
[panel.y]
value = "column:interval"
label = "Cents"
[[panel.reference]]
parameter = "threshold"
label = "{param:threshold} cents"
[[panel.annotate]]
selection = "first-below"
label = "{first} to {next:partial} ({result:interval})"
[panel.equation]
expression = "interval"
[[panel]]
title = "B  Nearest piano key"
type = "line-points"
[panel.y]
value = "field:midi.number"
label = "Nearest key"
tick-labels = "field:midi.name"
[[panel.annotate]]
selection = "first-repeated-key"
highlight = "pair"
shade = "row"
label = "{first} and {next:partial} share {field:midi.name}"
```
'''


def executable(value):
    found = shutil.which(value)
    if not found:
        raise argparse.ArgumentTypeError(f"executable not found: {value}")
    return str(Path(found).absolute())


def command(path):
    # mdBook parses the configured command as shell words, without a shell.
    return json.dumps(shlex.quote(path), ensure_ascii=False)


def main():
    parser = argparse.ArgumentParser(
        description=__doc__,
        epilog="Output must be a new directory outside the package source tree.",
    )
    parser.add_argument("--mathscribe", required=True, type=executable)
    parser.add_argument("--plotters", required=True, type=executable)
    parser.add_argument("--mdbook", required=True, type=executable)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--order", required=True, choices=("mathscribe-first", "plotters-first"))
    args = parser.parse_args()
    output = args.output.absolute()
    if os.path.lexists(output):
        parser.error("output must be a new directory")
    root = Path(__file__).resolve().parent.parent
    source = root / "examples/between-the-harmonics"
    if output.resolve().is_relative_to(root):
        parser.error("output must be outside the package source tree")
    # Create exclusively. On failure after this point the partial directory is
    # retained for inspection and is never overwritten on a subsequent run.
    try:
        output.mkdir()
    except OSError as error:
        parser.error(f"cannot create output directory: {error}")
    try:
        shutil.copytree(source, output, dirs_exist_ok=True, ignore=shutil.ignore_patterns("book"))
        config = (output / "book.toml").read_text()
        config = config.split("[output.epub]")[0]
        config = config.replace('command = "mdbook-mathscribe"', "command = " + command(args.mathscribe))
        if args.order == "plotters-first":
            config = config.replace('after = ["index", "links"]', 'after = ["index", "links", "plotters"]', 1)
        after = '["index", "links", "mathscribe"]' if args.order == "mathscribe-first" else '["index", "links"]'
        config += '\n[preprocessor.plotters]\ncommand = ' + command(args.plotters)
        config += '\nafter = ' + after + '\nrenderers = ["html"]\nassets = "plotters-assets"\nallow-source-writes = true\n'
        config += '\n[preprocessor.plotters.variants.narrow]\nthreshold = 90\n'
        (output / "book.toml").write_text(config)
        chapter = output / "src/part1/definition.md"
        text = chapter.read_text()
        start = text.index("```mathscribe,define\n")
        end = text.index("\n```", start)
        body = text[start + len("```mathscribe,define\n"):end]
        if body.count('source = "data/c2.json"') != 1:
            raise ValueError("unexpected harmonics data source")
        body = body.replace('source = "data/c2.json"', 'source = "../data/c2.json"')
        maths = output / "src/part1/maths"
        maths.mkdir(exist_ok=True)
        (maths / "harmonics.toml").write_text(body + "\n")
        chapter.write_text(text[:start] + text[end + len("\n```"):])
        second = output / "src/part1/second.md"
        with second.open("a") as page:
            page.write("\n## The intervals and keys\n\n")
            page.write(FIGURE.replace("RANGE", "[14, 24]"))
            page.write("\n### A closer view\n\n")
            page.write(FIGURE.replace('calculation = "maths/harmonics.toml"', 'calculation = "maths/harmonics.toml"\nvariant = "narrow"').replace("RANGE", "[20, 24]"))
        print(f"Staged book: {output}", flush=True)
        subprocess.run([args.mdbook, "build", str(output)], check=True)
        print(f"HTML: {output / 'book/index.html'}")
        print(f"Figures: {output / 'book/part1/second.html'}")
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"Staging failed: {error}", file=sys.stderr)
        print(f"Partial staged directory retained at {output}", file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()
