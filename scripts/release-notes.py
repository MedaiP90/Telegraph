#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Print the release notes of one version as Markdown.

Usage:
    scripts/release-notes.py <version>
    scripts/release-notes.py --self-test

The script reads the metainfo file, finds the <release> with the given version,
and converts its <description> to Markdown. Only <p> and <ul><li> are allowed.
It exits with a non-zero status when the release is missing or uses other elements.
"""

import sys
import xml.etree.ElementTree as ET
from pathlib import Path

METAINFO = Path(__file__).resolve().parent.parent / "data" / "io.github.MedaiP90.Telegraph.metainfo.xml"


def inline_text(element):
    """Return the text of an element with all white space collapsed."""
    if len(element):
        raise ValueError(f"<{element.tag}> must hold text only")
    return " ".join((element.text or "").split())


def description_to_markdown(description):
    """Convert a <description> element to Markdown."""
    blocks = []
    for child in description:
        if child.tag == "p":
            blocks.append(inline_text(child))
        elif child.tag == "ul":
            items = []
            for item in child:
                if item.tag != "li":
                    raise ValueError(f"<{item.tag}> is not allowed in <ul>")
                items.append(f"- {inline_text(item)}")
            blocks.append("\n".join(items))
        else:
            raise ValueError(f"<{child.tag}> is not allowed in <description>")
    return "\n\n".join(blocks)


def release_notes(metainfo_xml, version):
    """Return the Markdown notes of the release `version` in the metainfo text."""
    root = ET.fromstring(metainfo_xml)
    for release in root.iterfind("./releases/release"):
        if release.get("version") != version:
            continue
        description = release.find("description")
        if description is None:
            raise ValueError(f"release {version} has no <description>")
        notes = description_to_markdown(description)
        if not notes:
            raise ValueError(f"release {version} has an empty <description>")
        return notes
    raise ValueError(f"release {version} not found")


def self_test():
    """Check the converter with small inputs."""
    sample = """<component><releases>
      <release version="1.0">
        <description>
          <p>Hello
             world.</p>
          <ul><li>One</li><li>Two</li></ul>
        </description>
      </release>
      <release version="2.0"><description><p>Bad</p><ol><li>x</li></ol></description></release>
    </releases></component>"""
    assert release_notes(sample, "1.0") == "Hello world.\n\n- One\n- Two"
    for version in ("2.0", "3.0"):
        try:
            release_notes(sample, version)
        except ValueError:
            continue
        raise AssertionError(f"release {version} must fail")
    print("self-test passed")


def main(argv):
    if len(argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    if argv[1] == "--self-test":
        self_test()
        return 0
    try:
        print(release_notes(METAINFO.read_text(encoding="utf-8"), argv[1]))
    except (ValueError, OSError, ET.ParseError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
