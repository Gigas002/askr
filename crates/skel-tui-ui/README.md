# skel-tui-ui

skel's terminal design system, on `ratatui`: the look and the reusable widgets. **No domain
logic**: it depends on no workspace crate, and every widget takes plain values (a label, a
number, lines of text), so it is previewed and tested on its own and could serve another
project. The frontend (`skel-tui`) builds its widgets and screens from it.

May depend on: no workspace crate; restricted libraries: `ratatui`
([crates/README.md](../README.md)).

Three levels, each built only from those below it (docs/ARCHITECTURE.md §4.1):

| Level | Module | What |
| ----- | ------ | ---- |
| tokens | `tokens::theme` | colours and styles, in one place (the 16 basic colours) |
| atoms | `atoms::hint` | one key hint, `q quit`; greyed out when the key can't be used |
| | `atoms::meter` | a labelled bar in a range: `Count ███████░░░ 7/10` |
| molecules | `molecules::hints` | the hints line: hints in a row, dropped whole when there is no room |

Anything bigger knows the domain (a panel showing the counter): it is a widget in the
frontend, built from these. Paths name the level (`skel_tui_ui::atoms::meter::Meter`); the
crate root re-exports nothing.
