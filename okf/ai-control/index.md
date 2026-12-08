# AI control of the web client

* [Concept](/ai-control/concept.md) - three separate parts (product MCP, AI driver, test-env control), modes and the flow of one run
* [Driver tools](/ai-control/driver-tools.md) - the MCP tool surface of tools/ai-driver, with handles, annotations and what each tool may touch
* [Determinism](/ai-control/determinism.md) - how clock, data, randomness, waits and the browser are fixed so that a run and its replay agree
* [Evaluation](/ai-control/evaluation.md) - verdicts per requirement ID, deterministic checks, and how findings become tests
* [Concurrency and load](/ai-control/concurrency.md) - browser actors, thousands of simulated users, invariants
* [Safety](/ai-control/safety.md) - five layers that keep AI control away from production, and the abuse review
* [Decisions](/ai-control/open-points.md) - AC-Q1 to AC-Q5, decided by Claude under the owner's delegation of 2026-12-08
