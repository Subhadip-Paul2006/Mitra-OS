# Proposed resource budgets

Target 4 GB RAM with no GPU. Unmeasured goals: core background 30–60 MB; Ultra Lite combined idle under 100 MB and active under 500 MB where practical; near-zero sustained idle CPU without listening. Define per-component caps before implementation and fail gracefully under pressure. Measure private bytes, working set, CPU, handles, startup and queue depth on Windows 10/11 x64.
