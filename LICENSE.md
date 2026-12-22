# MIT License

Copyright (c) 2026 Berto J. Rico & DomlyOS Contributors.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

---

## Third-Party Licenses

DomlyOS is built on top of Debian 13 ("trixie") and includes components from
multiple upstream projects. The following table lists the major components and
their licenses:

### Base System

| Component | License | Purpose |
|---|---|---|
| Debian 13 (trixie) | Various (see below) | Base distribution |
| Linux kernel | GPL-2.0 | Kernel |
| systemd | LGPL-2.1+ | init system |
| GNU coreutils | GPL-3.0 | Core utilities |

### Debian 13 Packages

Debian 13 ("trixie") contains many packages with different licenses. Most use
the GPL, LGPL, MIT, or Apache licenses. See the individual package licenses for
details.

**Common licenses in Debian:**

- **GNU General Public License (GPL)** — most core programs (e.g., `bash`, `coreutils`)
- **GNU Lesser General Public License (LGPL)** — some libraries
- **MIT License** — many Perl modules and small utilities
- **Apache License 2.0** — some additional software

### Desktop Environment

| Component | License | Purpose |
|---|---|---|
| Hyprland | BSD-3-Clause | Wayland compositor |
| Quickshell | GPL-3.0 | Desktop shell |
| Wayland | MIT | Protocol |
| wlroots | MIT | Wayland utilities |
| Xwayland | MIT | X11 compatibility |

### Data & AI Stack

| Component | License | Purpose |
|---|---|---|
| DuckDB | MIT | SQL engine |
| Polars | MIT | DataFrame library |
| marimo | Apache-2.0 | Reactive notebooks |
| Harlequin | MIT | SQL TUI |
| uv | MIT/Apache-2.0 | Python package manager |
| Podman | Apache-2.0 | Container engine |
| SOPS | MIT | Secret management |
| age | BSD-3-Clause | Encryption |
| llama.cpp | MIT | LLM inference |

### Build System

| Component | License | Purpose |
|---|---|---|
| mkosi | MIT/CC0 | OS image builder |
| systemd-repart | LGPL-2.1+ | Partition management |
| ukify | GPL-2.0 | Unified kernel images |

---

## License Summary

DomlyOS is licensed under the **MIT License**. This is a permissive license
that allows almost unrestricted use with minimal restrictions.

The MIT license:

- **Allows** commercial use.
- **Allows** modification.
- **Allows** distribution.
- **Allows** private use.
- **Requires** license preservation (copyright notice).
- **Requires** license and copyright notice.
- **Does not** hold liable (no warranty).

---

## GPL Components

DomlyOS includes some GPL-licensed components (notably Bash, which uses
GPL-3.0-or-later). When you distribute DomlyOS, you must comply with the GPL.

### GPL Obligations

When distributing DomlyOS (or derivatives), you must:

1. **Provide source** — include complete system source.
2. **License under GPL** — the GPL applies in its entirety.
3. **Preserve notices** — preserve copyright and license notices.
4. **State changes** — include notices for modified files.

### GPL Compatibility

The GPL requires that the work be licensed under the GPL. When combining GPL
and MIT code, the combined work must be under the GPL. This is why combining
GPL and MIT code requires GPL compliance.

The GPL does **not** allow proprietary derivative works.

### Acceptable MDPL

Some projects use the "Mozilla Developer Public License" (MDPL) as a variation.
The MDPL does not have the same compatibility requirements as the GPL, allowing
combining MDPL with proprietary code.

---

## Community License Agreement

For enterprise use where GPL compliance is not desired, DomlyOS offers a
**Community License Agreement**:

- **Pros** — allow proprietary use, avoid GPL, provide license.
- **Cons** — run by non-open-source organization, waiting list, risk of license retraction.

For complete terms, contact [license@bertrico.com](mailto:license@bertrico.com).

---

## Questions?

If you have questions about licensing, please contact:

- **Email:** [license@domlyos.org](mailto:license@bertrico.com)
- **Documentation:** https://docs.bertrico.com

---

**Compiled with ☕ and Overfitted to Perfection By Bert Rico**

*Data & On-device Models, Locally Yours; because your data deserves respect & privacy.*