# ADR 075: Advisory duration thresholds · `rec:adr:075-advisory-duration-thresholds`

**Decision (Statement)** · `dec:workspace:advisory-duration-thresholds`

Meson checks warn on elapsed duration and preserve child outcomes. The paper driver and standalone captures warn once beyond the configured wall or cumulative CPU threshold. They terminate an invocation after that much inactivity without CPU advancement or output growth, or that much CPU consumption since stream, TeX log or cache growth. Without process accounting only output refreshes the idle deadline.

**Reasons (Why)** · `arg:workspace:advisory-duration-reasons`

Scheduling delays and simultaneous multithreading change elapsed and charged execution times for identical work. Format construction and page production can advance different files. Observing both distinguishes useful computation from a silent loop or sleeping engine across a wider range of machines.

**Declined (Alternatives)** · `arg:workspace:advisory-duration-declined`

A larger fixed deadline moves the same failure to a different contention level. Resetting at pass banners multiplies the budget while missing progress within a pass. CPU accounting alone misses sleeping children.

**Consequences (Accepted)** · `arg:workspace:advisory-duration-consequences`

Non-engine checks have no Meson wall kill. A process emitting bytes indefinitely can refresh progress indefinitely. Warnings aid diagnosis while byte comparisons, pass counts, convergence bounds and child failures still decide acceptance.

**Amendment (Duration interpretation)** · `amend:workspace:advisory-duration-thresholds`

| Clause and home | Before | After |
| --- | --- | --- |
| ADR 013 Decision | “no limit, default or pin is raised to make a check pass.” | Configured durations retain their values and govern warnings and engine stagnation as stated above. |
| ADR 020 Decision | “Meson 1.11.2 describes the dependency graph and Ninja 1.13.2 schedules it.” | Meson retains graph ownership and delegates duration reporting to the check adapter with its own elapsed termination disabled. |
