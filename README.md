# lazyweek

A contributor's git activity, week by week, in the terminal: a grid of repos × weeks, then the detail of a week down to the commit. It reads your repos and never writes to them.

## Install

You need `git` and [Rust](https://rustup.rs) 1.88 or later.

```bash
git clone https://github.com/gilles-g/lazyweek.git
cd lazyweek
make install
```

or, without `make`, `cargo install --path . --locked`. The binary goes to `~/.cargo/bin`.

Developed and tested on Linux. macOS has not been tried, Windows is not planned.

## First run

```bash
lazyweek
```

`~/.config/lazyweek/config.toml` is created with what your machine already knows:

```toml
workspace = "/home/jane/workspace"
contributor = "jane@example.com"
week_count = 12
excluded_directories = []
```

| Message | What to fix in that file |
|---|---|
| `There is no directory "…" to look for repositories in` | `workspace`: the directory holding your repos, as an absolute path, without `~` |
| `There is no contributor in the configuration` | `contributor`: the email of your commits |

Repos are searched up to three levels below `workspace`. Add the directories to skip to `excluded_directories`.

## Usage

The current week is the first column.

| Key | Effect |
|---|---|
| `→` `←` | go back in time, come back towards today |
| `↑` `↓` | choose a repo |
| `Enter` | open the repo, then unfold its commits |
| `+` `-` | more or fewer weeks |
| `r` | read the repos again |
| `?` | every key |
| `q` | quit |

```bash
lazyweek --weeks 26
lazyweek --week 2026-W31
lazyweek | less
```

## Development

`make help` lists the targets. `make snapshots` accepts the new screen snapshots of `tests/snapshots/`, to review in the diff. `make smoke` needs `tmux`.

The business rules and the decisions are in [SPECS.md](SPECS.md), in French.
