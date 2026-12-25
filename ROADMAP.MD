# Terminal Garden Roadmap

A small garden that lives in your terminal and keeps growing while it's closed.

Each milestone ends with something you can run. Finish one before starting the next.

## Core decisions

- **Growth is based on elapsed time.** The garden saves when it was last updated. On launch, it works out how much time has passed and catches up. No background process is needed.
- **The simulation is separate from the drawing.** Garden logic knows nothing about the terminal, so it can be tested on its own.
- **Randomness is seeded.** The same seed gives the same plant shape every time, so plants don't change between launches.

**Crates:** `ratatui` (terminal UI, with its `crossterm` backend for input), `serde` + `serde_json` (save file), `chrono` (local time), `rand` + `rand_chacha` (reproducible randomness), `directories` (where to store the save)

## Milestone 0: Setup

- [x] Install Rust with `rustup`
- [x] Run `cargo init` in this folder
- [x] Open a full-screen `ratatui` window that shows a title
- [x] Quit with `q` and leave the terminal in a clean state

**Done when:** `cargo run` opens an empty garden and `q` closes it.

**You'll learn:** cargo, crates, `Result`, the event loop

## Milestone 1: One living plant (first version)

- [x] `Plant` struct with a species, a seed and an age
- [x] `Stage` enum: seed, sprout, young, mature, blooming
- [x] Draw the ground and a different shape for each stage
- [x] Sky color that follows local time: dawn, day, dusk, night
- [x] Save on quit, load on start
- [x] Catch up on growth that happened while closed
- [x] A speed-up option for testing, such as `--speed 1000`
- [x] Tests for growth stages and catching up

**Done when:** you can close the garden, come back later and find the plant has grown.

**You'll learn:** structs, enums, `match`, ownership, serialization, unit tests

## Milestone 2: A real garden

- [x] Several plants, each in its own spot
- [x] Move a cursor with the arrow keys
- [x] Plant a seed, water a plant, remove a plant
- [x] Soil moisture that drops over time
- [x] Thirsty plants droop and grow slowly, but don't die
- [x] 4 species, such as sunflower, fern, cactus and tulip
- [x] Info panel for the selected plant

**Done when:** you can plant and look after a garden of mixed species.

**You'll learn:** `Vec`, borrowing, traits, input handling

## Milestone 3: Sky, weather and seasons

- [x] Sun and moon that move across the sky, and stars at night
- [x] Weather: clear, cloudy, rain, wind, snow
- [x] Rain waters the garden
- [x] Seasons based on the real date, with changing colors
- [x] Species that prefer certain seasons
- [x] Animation: swaying plants, falling rain and drifting snow

**Done when:** the garden looks different depending on when you open it.

**You'll learn:** state machines, particles, frame timing

## Milestone 4: Make it beautiful

- [x] Procedurally grown plants, so no two look the same
- [x] Smooth color gradients for the sky
- [x] Visitors: butterflies by day, fireflies at night, bees near blooms
- [x] Color themes
- [x] Handle small terminals and resizing

**Done when:** you want to leave it open just to look at it.

**You'll learn:** recursion, L-systems, color blending

## Milestone 5: Fed by your code

- [x] Config file listing the git repositories to watch
- [x] Read new commits since the last visit
- [x] Commits give the garden sunlight or nutrients
- [x] Commit streaks unlock rare species
- [x] Limit the bonus per day, so many tiny commits don't break the balance

**Done when:** a day of coding visibly changes the garden.

**You'll learn:** config files, running or reading git from Rust, error handling

## Milestone 6: Share it

- [x] README with a recording of the garden
- [x] `terminal-garden status` command that prints a one-line summary
- [x] Release build and `cargo install` support
- [x] Automatic tests and lint checks on GitHub

**Done when:** someone else can install it and grow their own.

**You'll learn:** releases, documentation, CI

## Milestone 7: New varieties

- [x] Genes that a plant can pass on
- [x] Cross two blooming plants into a new seed
- [x] Hybrids of different species
- [x] Color mutations
- [x] Plants from older saves keep their look

**Done when:** you can breed a plant that nobody has seen before.

**You'll learn:** inheritance, optional data, keeping old saves working

## Planned structure

```text
src/
  main.rs      startup, event loop, shutdown
  app.rs       app state and key handling
  garden.rs    the garden and its update step
  plant.rs     species, stages and growth
  sky.rs       time of day
  weather.rs   weather and seasons
  scenery.rs   drawing the sky and weather
  visitors.rs  butterflies, bees and fireflies
  color.rs     blending colors, themes
  save.rs      loading and saving
  config.rs    settings file
  code.rs      reading commits, streaks
  genes.rs     looks, inheritance and crossing
  art.rs       what each plant looks like
  ui.rs        layout and drawing
```

Start with fewer files and split them up as they grow.

## Later ideas

- Seeds that spread on their own, carried by bees
- A journal of notable moments, such as first blooms
- Real local weather
- Visiting a friend's garden

## Next step

All milestones are done. Pick something from the later ideas.
