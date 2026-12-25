# Terminal Garden

A small garden that lives in your terminal. Plants grow in real time, even while
it's closed, and your git commits help them along.

![Plants growing through two days and nights](assets/garden.gif)

- **Every plant is unique.** Its shape and colors grow from its own seed.
- **The sky follows your clock**, with sun, moon, stars, weather and seasons.
- **Your code feeds it.** Commits speed up growth, and committing several days in a
  row unlocks rare species.
- **Nothing dies.** Thirsty plants droop and grow slowly until you're back.

## Install

Download the file for your system from the
[releases page](https://github.com/makhmudov-otabek/terminal-garden/releases),
unpack it and run `terminal-garden`.

Or build it yourself with [Rust](https://rustup.rs) 1.89 or newer:

```sh
cargo install --locked --git https://github.com/makhmudov-otabek/terminal-garden
```

It runs on Linux, macOS and Windows, and looks best in a terminal with 24-bit color
that is at least 60 columns wide.

## Play

Run `terminal-garden`. Your first sunflower is already planted.

| Key | Action |
|---|---|
| `←` `→` | Choose a spot |
| `1`–`6` | Plant something in an empty spot |
| `w` | Water |
| `c` | Cross two blooming plants |
| `x` twice | Remove a plant |
| `t` | Change the color theme |
| `q` | Quit |

| Plant | Blooms after | Favorite season | Unlocked by |
|---|---|---|---|
| Sunflower | 3 days | Summer | |
| Fern | 2¼ days | Autumn | |
| Cactus | 6 days | Winter | |
| Tulip | 1½ days | Spring | |
| Moonflower | 4½ days | Summer | 3-day commit streak |
| Bonsai | 12 days | Autumn | 7-day commit streak |

Those times are for watered plants. They grow 1.5 times faster in their favorite
season. Rain waters the garden for you.

To see it all quickly, run `terminal-garden --speed 2000`. It uses a separate garden,
so your real one is safe.

## Cross plants

Press `c` on a blooming plant to take its pollen, then `c` on another one. Their seed
goes into the nearest empty spot.

The child grows the body of one parent and mixes in the other's genes: stem, leaves,
flowers and colors. Different species can be crossed too, so you can grow a cactus
with a tulip on top. Now and then a color appears that neither parent has.

## Feed it with commits

The first run creates a settings file. `terminal-garden --help` shows where it is.
List your repositories in it:

```toml
repos = ['~/Projects/my-app', '~/Projects/website']
```

Each of your commits gives every plant an extra hour of growth, up to 6 a day.
The garden only reads your repositories, and never uses the network.

## Status line

`terminal-garden status` prints a summary for a shell prompt or status bar:

```text
winter · night · snow · 3 plants · 1 thirsty · 4-day streak
```

## Performance

Measured with 7 plants in the rain, on an Intel Core i7-12700H running Linux:

| | Normal window (80×24) | Large window (200×55) |
|---|---|---|
| Memory | 3.7 MB | 4.5 MB |
| Processor (of one core) | 0.5% | 1.9% |

The program is a single file of about 1 MB. See the full results and how they were
measured in [English](TEST_ENG.MD) or [Uzbek](TEST_UZ.MD).

## License

[MIT](LICENSE)
