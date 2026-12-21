# An Introduction to Probability Theory and Its Applications

Independent study notes on William Feller's two volumes. This companion follows **Volume I, third edition (1968)** and **Volume II, second edition (1971)**, both from Wiley. They are explicitly labeled alternatives to the original printings: sources for Volumes I (1950) and II (1966) did not establish a complete, verified first-edition section order.

Open the [chapter index](CHAPTERS.md), or run `python3 -m http.server 8000` here and visit `http://localhost:8000` for the searchable reader. The notes and examples are self-contained; the reader loads public CDN copies of its rendering libraries.

## How the volumes fit together

- **Volume I:** Start with finite outcomes and counting, then see how conditioning, first passage and generating functions turn many histories into tractable recurrences.
- **Volume II:** Carry those ideas into distributions on continuous spaces, convergence, transforms and processes. For each limit, ask what converges and which assumptions justify the passage.
- **Across volumes:** Try the [exact absorbing-walk lab](examples.md). The probability of crossing a boundary by the deadline is not the probability of ever crossing it.

![Absorbing boundaries](diagrams/walk.svg)

See the [edition and source notes](REFERENCES.md). The commentary, practice problems, code and diagram are original.
