# lazyweek

A contributor's git activity, week by week, in the terminal: a grid of repos × weeks, then the detail of a week down to the commit. It reads your repos and never writes to them.

![Browsing the weeks, following one repo down to its commits, widening the range to 26 weeks](doc/images/demo.gif)

## Install

You need `git`. The binaries are on the [releases page](https://github.com/gilles-g/lazyweek/releases):

```bash
# or aarch64-unknown-linux-musl, x86_64-apple-darwin, aarch64-apple-darwin
target=x86_64-unknown-linux-musl
mkdir -p ~/.local/bin
curl -fL "https://github.com/gilles-g/lazyweek/releases/latest/download/lazyweek-$target.tar.gz" | tar -xz -C ~/.local/bin
```

`~/.local/bin` must be in your `PATH`. The Linux binaries are static: they run on any distribution.

From source, with [Rust](https://rustup.rs) 1.88 or later, the binary goes to `~/.cargo/bin`:

```bash
git clone https://github.com/gilles-g/lazyweek.git
cd lazyweek
make install
```

Developed on Linux. On macOS the tests pass, but nobody has used it yet. Windows is not planned.

## Try it

`make demo` opens lazyweek on a made-up workspace: seven repos, six months of commits up to today. It touches neither your repos nor your configuration.

## First run

```bash
lazyweek
```

`~/.config/lazyweek/config.toml` (on macOS, `~/Library/Application Support/lazyweek/config.toml`) is created with what your machine already knows:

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

The current week is the first column. Choose a repo in the grid to follow it alone, week after week.

| Key | Effect |
|---|---|
| `→` `←` | go back in time, come back towards today |
| `↑` `↓` | choose a repo: the detail shows nothing else |
| `Enter` | go to the detail, then unfold the commits |
| `Esc` | back to the grid, then to all repos |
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

The animation of this page is recorded from the made-up workspace: `make demo-record` rewrites `doc/images/demo.gif` (needs `vhs`, `ttyd` and `ffmpeg`).

To release, set the version in `Cargo.toml`, then push the matching tag, `v0.1.0` for example: GitHub Actions tests, builds and publishes the binaries. Started by hand, or by a pull request that changes it, the same workflow does everything but publish.

The business rules and the decisions are in [SPECS.md](SPECS.md), in French.

## License

MIT, see [LICENSE](LICENSE).
