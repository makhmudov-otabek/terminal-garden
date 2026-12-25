# Test results

Terminal Garden 0.1.0 (commit `200a581`), 26 December 2026.

**In short:** the program takes about 4 MB of RAM, uses less than 2% of one processor core, and passes all 67 automated tests.

## Memory and processor

| Measurement | Normal window (80×24) | Large window (200×55) |
|---|---|---|
| RAM (RSS) | 3.7 MB | 4.5 MB |
| Its own share (PSS) | 0.9 MB | 1.7 MB |
| Processor (of one core) | 0.53% | 1.87% |

- **RSS** is all the memory the program is using, including system libraries it shares with other programs.
- **PSS** divides shared libraries among the programs that use them, so it is smaller.
- **A large window** needs more because it has over 5 times as many characters to draw.

## Speed and size

| Measurement | Result |
|---|---|
| `terminal-garden status`, garden just closed | 1.5 ms |
| `terminal-garden status`, garden closed for 1 year | 1.4 ms |
| Screen updates | about 10 per second |
| Program file size | 1.2 MB |

- **A year away makes no noticeable difference.** The garden works through the time that passed in 3-hour blocks, not second by second. A year is only 2,920 blocks. The 0.1 ms between the two results is measurement noise.
- **10 updates per second** is a deliberate choice: enough for the animation, and easy on the battery. It is a setting in the code, not a measured result.

## Automated tests

| Module | Tests | What they check |
|---|---|---|
| `ui` | 11 | the screen, small windows, text that fits |
| `garden` | 9 | growth while closed, old save files |
| `plant` | 8 | growth stages, thirst, rain, seasons |
| `app` | 7 | keys, rewards for commits |
| `code` | 6 | reading from git, streaks, the daily limit |
| `scenery` | 6 | sky colors, sun and moon, rain and snow |
| `art` | 4 | the unique look of each plant |
| `config` | 3 | the settings file and mistakes in it |
| `save` | 3 | saving, loading, damaged files |
| `weather` | 3 | seasons and weather |
| `color` | 2 | colors and themes |
| `main` | 2 | command-line options |
| `visitors` | 2 | butterflies, bees and fireflies |
| `sky` | 1 | times of day |
| **Total** | **67** | **all passed** |

| System | Result |
|---|---|
| Linux | passed |
| Windows | passed |
| macOS | passed |

The tests on all three systems ran on GitHub Actions. Nobody has yet opened the garden itself by hand on Windows or macOS.

## How it was measured

- **Computer:** Intel Core i7-12700H, Linux 7.3.6.
- **Program:** the release version, installed with `cargo install`.
- **Garden:** 7 plants, in spring, in the rain. Rain was chosen because its animation never stops moving.
- **Memory and processor:** the program ran inside `tmux` and was watched for 30 seconds. The numbers come from `/proc`.
- **Response time:** each case was run 50 times, and the table shows the middle value (the median).

## Limitations

- The memory and processor time used by the terminal itself are not included.
- If repositories are listed in the settings, `git` also runs briefly every minute. That was not measured.
- The results are from one computer and may differ on others.
- `cargo run` opens the development version, which is slower than the results shown here.

## Check it yourself

```sh
cargo test --locked
```

To see the program's memory and processor use while it is open (Linux):

```sh
ps -o rss,pcpu,comm -C terminal-garden
```

`rss` is in kilobytes. `pcpu` is the average percentage since the program was opened.
