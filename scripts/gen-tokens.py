#!/usr/bin/env python3
"""Port the Crewboard design system (Quiet palette) into Rust consts.

Reads the canonical web sources and writes two generated files:
  crates/ds/src/generated.rs   CSS var -> Rust const (light / dark / scale / motion)
  crates/ds/TOKENS-MAP.md      CSS var -> Rust const -> gpui-kit Theme field

Usage: scripts/gen-tokens.py [--web <crewboard web-next dir>] [--check]
Same token names as the CSS (--surface-card -> SURFACE_CARD). Do not edit the outputs.
"""

from __future__ import annotations

import argparse
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT_WEB = pathlib.Path.home() / "project/crewboard-wt/quiet-theme/web-next"

LIGHT = {':root': 1, ':root[data-palette="quiet"]': 2, ':root[data-palette="quiet"]:not(.dark)': 3}
DARK = {':root': 1, '.dark': 1, ':root[data-palette="quiet"]': 2, ':root[data-palette="quiet"].dark': 3}

# gpui-kit ThemeColor field <- CSS var. One place; crates/ds/src/kit.rs applies it.
KIT_FIELDS = {
    "surface-shell": ["background", "list", "table"],
    "surface-tray": ["title_bar", "tab_bar", "sidebar", "status_bar"],
    "surface-card": ["muted", "secondary", "group_box", "tab_active", "list_head", "table_head"],
    "surface-overlay": ["popover"],
    "content-primary": ["foreground", "secondary_foreground", "accent_foreground", "popover_foreground", "group_box_foreground", "sidebar_foreground", "tab_active_foreground"],
    "content-secondary": ["muted_foreground", "tab_foreground"],
    "border-hair": ["window_border", "title_bar_border", "sidebar_border", "table_row_border"],
    "border-line": ["border", "input"],
    "accent-key": ["primary", "primary_hover", "primary_active", "button_primary", "button_primary_hover", "button_primary_active", "ring", "caret", "switch", "slider_bar", "progress_bar"],
    "accent-key-fg": ["primary_foreground", "button_primary_foreground"],
    "accent-key-ink": ["link", "link_hover", "link_active"],
    "accent-key-soft": ["selection"],
    "status-emerald": ["success"],
    "status-cobalt": ["info"],
    "status-amber": ["warning"],
    "status-crimson": ["danger"],
    "state-hover": ["accent", "list_hover", "secondary_hover", "table_hover"],
    "state-selected": ["list_active", "table_active", "sidebar_accent"],
}


def strip_comments(css: str) -> str:
    return re.sub(r"/\*.*?\*/", "", css, flags=re.S)


def blocks(css: str):
    for m in re.finditer(r"([^{}]+)\{([^{}]*)\}", css):
        selectors = [s.strip() for s in m.group(1).split(";")[-1].split(",")]
        decls = dict(re.findall(r"--([\w-]+)\s*:\s*([^;]+);", m.group(2)))
        line = css[: m.start(2)].count("\n") + 1
        yield selectors, decls, line


def cascade(css: str, rank: dict[str, int]) -> dict[str, str]:
    hits = []
    for selectors, decls, line in blocks(css):
        spec = max((rank[s] for s in selectors if s in rank), default=0)
        if spec:
            hits.append((spec, line, decls))
    out: dict[str, str] = {}
    for _, _, decls in sorted(hits, key=lambda h: (h[0], h[1])):
        out.update({k: v.strip() for k, v in decls.items()})
    return out


def resolve(value: str, env: dict[str, str], depth: int = 0) -> str:
    if depth > 20:
        return value
    def sub(m: re.Match[str]) -> str:
        name, fallback = m.group(1), m.group(2)
        if name in env:
            return resolve(env[name], env, depth + 1)
        return fallback.strip() if fallback else m.group(0)
    return re.sub(r"var\(--([\w-]+)\s*(?:,\s*([^()]*))?\)", sub, value)


def parse_color(v: str):
    v = v.strip()
    if v == "transparent":
        return (0, 0.0)
    m = re.fullmatch(r"#([0-9a-fA-F]{3,8})", v)
    if m:
        h = m.group(1)
        if len(h) in (3, 4):
            h = "".join(c * 2 for c in h)
        alpha = int(h[6:8], 16) / 255 if len(h) == 8 else 1.0
        return (int(h[:6], 16), alpha)
    m = re.fullmatch(r"rgba?\(\s*([\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)(?:\s*[,/]\s*([\d.]+%?))?\s*\)", v)
    if m:
        r, g, b = (int(float(x)) for x in m.groups()[:3])
        a = m.group(4)
        alpha = 1.0 if a is None else (float(a[:-1]) / 100 if a.endswith("%") else float(a))
        return ((r << 16) | (g << 8) | b, alpha)
    m = re.fullmatch(r"color-mix\(in srgb,\s*(.+?)\s+([\d.]+)%\s*,\s*(.+?)(?:\s+([\d.]+)%)?\s*\)", v)
    if m:
        a, p, b = parse_color(m.group(1)), float(m.group(2)) / 100, parse_color(m.group(3))
        if a is None or b is None:
            return None
        if b[1] == 0.0:
            return (a[0], round(a[1] * p, 4))
        if a[1] == 1.0 and b[1] == 1.0:
            mix = [round(((a[0] >> s) & 255) * p + ((b[0] >> s) & 255) * (1 - p)) for s in (16, 8, 0)]
            return ((mix[0] << 16) | (mix[1] << 8) | mix[2], 1.0)
    return None


def classify(v: str):
    c = parse_color(v)
    if c is not None:
        rgb, alpha = c
        ctor = f"Color::hex(0x{rgb:06X})" if alpha == 1.0 else f"Color::hex(0x{rgb:06X}).with_alpha({alpha!r})"
        return "Color", ctor
    m = re.fullmatch(r"(-?[\d.]+)(px|rem)", v)
    if m:
        px = float(m.group(1)) * (16 if m.group(2) == "rem" else 1)
        return "f32", f"{px:g}_f32"
    m = re.fullmatch(r"(-?[\d.]+)(ms|s)", v)
    if m:
        ms = float(m.group(1)) * (1000 if m.group(2) == "s" else 1)
        return "u64", f"{round(ms)}"
    m = re.fullmatch(r"cubic-bezier\(\s*([-\d.]+)\s*,\s*([-\d.]+)\s*,\s*([-\d.]+)\s*,\s*([-\d.]+)\s*\)", v)
    if m:
        return "Bezier", "Bezier([{}])".format(", ".join(f"{float(x):g}_f32" for x in m.groups()))
    if re.fullmatch(r"-?[\d.]+", v):
        return "f32", f"{float(v):g}_f32"
    return None


def const_name(css_var: str, kind: str) -> str:
    name = re.sub(r"[^A-Za-z0-9]", "_", css_var).upper()
    if kind == "u64" and not name.endswith("_MS"):
        name += "_MS"
    return name


def motion_ts(src: str):
    out = []
    for name, sec in re.findall(r"export const (DURATION_\w+) = ([\d.]+)", src):
        out.append((name + "_MS", "u64", str(round(float(sec) * 1000))))
    for name, body in re.findall(r"export const (SPRING_\w+) = \{(.*?)\}", src, flags=re.S):
        vals = {k: float(v) for k, v in re.findall(r"(stiffness|damping|mass):\s*([\d.]+)", body)}
        if len(vals) == 3:
            out.append((name, "Spring", "Spring {{ stiffness: {stiffness:g}_f32, damping: {damping:g}_f32, mass: {mass:g}_f32 }}".format(**vals)))
    m = re.search(r"export const EASE_STANDARD = \[([^\]]+)\]", src)
    if m:
        out.append(("EASE_STANDARD", "Bezier", "Bezier([{}])".format(", ".join(f"{float(x):g}_f32" for x in m.group(1).split(",")))))
    return out


def meanings(manifest: str) -> dict[str, str]:
    return {t: m for t, m in re.findall(r'token:\s*"--([\w-]+)",\s*meaningEn:\s*"([^"]*)"', manifest)}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--web", type=pathlib.Path, default=DEFAULT_WEB)
    ap.add_argument("--check", action="store_true", help="fail if outputs are stale")
    args = ap.parse_args()
    web = args.web
    css = strip_comments((web / "src/styles/tokens.css").read_text())
    motion = (web / "src/lib/motion.ts").read_text()
    manifest = (web / "src/design-system/manifest.ts").read_text()
    rev = subprocess.run(["git", "-C", str(web), "log", "-1", "--format=%h", "--", "src/styles/tokens.css"],
                         capture_output=True, text=True, check=False).stdout.strip() or "unknown"

    env = {"light": cascade(css, LIGHT), "dark": cascade(css, DARK)}
    typed = {mode: {} for mode in env}
    skipped: dict[str, str] = {}
    for mode, vals in env.items():
        for name, raw in vals.items():
            got = classify(resolve(raw, vals))
            if got:
                typed[mode][name] = got
            else:
                skipped[name] = resolve(raw, vals)
    names = sorted(set(typed["light"]) | set(typed["dark"]))
    scale, light, dark = [], [], []
    for n in names:
        l, d = typed["light"].get(n), typed["dark"].get(n)
        if l and d and l[0] != "Color" and l == d:
            scale.append((n, l))
        else:
            if l:
                light.append((n, l))
            if d:
                dark.append((n, d))

    def emit(items):
        return "\n".join(f"    pub const {const_name(n, k)}: {k} = {v};" for n, (k, v) in items)

    header = (f"// @generated by scripts/gen-tokens.py from crewboard-wt/quiet-theme@{rev}\n"
              "// web-next/src/styles/tokens.css (Quiet), src/lib/motion.ts. Do not edit by hand.\n"
              "#![allow(clippy::unreadable_literal, clippy::excessive_precision, reason = \"generated token table\")]\n\n"
              "use crate::tokens::{Bezier, Color, Spring};\n\n")
    rs = header
    rs += "/// Quiet light (`:root[data-palette=\"quiet\"]:not(.dark)` over `:root`).\npub mod light {\n    use super::Color;\n    #[allow(unused_imports, reason = \"some modes carry no curves\")]\n    use super::Bezier;\n" + emit(light) + "\n}\n\n"
    rs += "/// Quiet dark (`:root[data-palette=\"quiet\"].dark` over `.dark`).\npub mod dark {\n    use super::Color;\n    #[allow(unused_imports, reason = \"some modes carry no curves\")]\n    use super::Bezier;\n" + emit(dark) + "\n}\n\n"
    rs += "/// Mode-independent scale: spacing, radii, type, durations (ms), curves.\npub mod scale {\n    use super::Bezier;\n" + emit(scale) + "\n}\n\n"
    rs += "/// `src/lib/motion.ts` (framer-motion values; durations converted to ms).\npub mod motion_ts {\n    use super::{Bezier, Spring};\n" + "\n".join(
        f"    pub const {n}: {k} = {v};" for n, k, v in motion_ts(motion)) + "\n}\n"

    mean = meanings(manifest)
    field_of = {css: ", ".join(f) for css, f in KIT_FIELDS.items()}
    md = [f"# TOKENS-MAP — Crewboard design system → Rust `ds` → gpui-kit",
          "",
          f"Generated by `scripts/gen-tokens.py` from `crewboard-wt/quiet-theme@{rev}` (`web-next/src/styles/tokens.css`, Quiet palette; `src/lib/motion.ts`; meanings from `src/design-system/manifest.ts`). Do not edit; rerun the script.",
          "",
          f"Ported: {len(names)} CSS vars ({len(light)} light, {len(dark)} dark, {len(scale)} scale) + {len(motion_ts(motion))} motion.ts values. Not ported (fonts, shadows, gradients, keywords): {len(skipped)}, listed at the end.",
          "",
          "Rust path: `ds::generated::{light,dark}::NAME` for colours, `ds::generated::scale::NAME` for everything mode-independent. Per-app overrides sit on top in `crates/ds/src/theme.rs`; `crates/ds/src/kit.rs` writes the gpui-kit fields below.",
          "",
          "## Mapped onto gpui-kit `ThemeColor`",
          "",
          "| CSS var | Rust const | gpui-kit field(s) | light | dark | meaning (manifest) |",
          "|---|---|---|---|---|---|"]
    for css_var, fields in field_of.items():
        l = typed["light"].get(css_var, ("", "(derived in kit.rs)"))[1]
        d = typed["dark"].get(css_var, ("", "(derived in kit.rs)"))[1]
        md.append(f"| `--{css_var}` | `{const_name(css_var, 'Color')}` | {fields} | `{l}` | `{d}` | {mean.get(css_var, '')} |")
    md += ["", "## All ported tokens", "", "| CSS var | Rust const | kind | light | dark |", "|---|---|---|---|---|"]
    for n in names:
        l, d = typed["light"].get(n), typed["dark"].get(n)
        kind = (l or d)[0]
        md.append(f"| `--{n}` | `{const_name(n, kind)}` | {kind} | `{l[1] if l else ''}` | `{d[1] if d else ''}` |")
    md += ["", "## motion.ts", "", "| TS const | Rust const | value |", "|---|---|---|"]
    md += [f"| `{n.removesuffix('_MS')}` | `motion_ts::{n}` | `{v}` |" for n, _, v in motion_ts(motion)]
    md += ["", "Note: `motion.ts` DURATION_* (140/220/260/160 ms) differ from tokens.css `--duration-*` (120/200/240/120 ms). CRITERIA §7 uses the tokens.css set; the apps use `scale::DURATION_*`.",
           "", "## Not ported", "", "| CSS var | resolved value |", "|---|---|"]
    md += [f"| `--{n}` | `{v[:80].replace('|', '/')}` |" for n, v in sorted(skipped.items())]
    outputs = {ROOT / "crates/ds/src/generated.rs": rs, ROOT / "crates/ds/TOKENS-MAP.md": "\n".join(md) + "\n"}
    stale = [p for p, text in outputs.items() if not p.exists() or p.read_text() != text]
    if args.check:
        for p in stale:
            print(f"stale: {p.relative_to(ROOT)}", file=sys.stderr)
        return 1 if stale else 0
    for p, text in outputs.items():
        p.write_text(text)
    print(f"tokens: {len(names)} ported ({len(light)} light / {len(dark)} dark / {len(scale)} scale), {len(skipped)} not ported, rev {rev}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
