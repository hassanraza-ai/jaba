# Q4 · Application maturity

[Quality index](README.md) · [School register S1–S8](../school-application.md) · [Libraries](../v0.10.md)

Build a second small application in ordinary Jaba to challenge the school examples. Use a fictional shop and integer stock. Keep it usable offline without an IDE, paid dependency or account.

- [ ] In progress. Deliver a stock ledger with receipts, sales, insufficient stock, invalid quantities and a closing report. Include a Pashto guide, example input and exact output. A rejected entry must leave the balance unchanged.
- [ ] Check both optimization modes, locked offline operation, empty input, mixed-script numbers, boundary values and a second replay. Compare against an independent calculation and verify input bytes are unchanged.
- [ ] Recheck the school register on an installed kit, including rejected edits, commit, rollback, browser export, migration backup and restoration. Preserve synthetic names and distinguish missing marks from zero.

Record friction in the appropriate language or library module before adding APIs. Keep persistence, billing, taxes, multi-user access and real data outside the example. After review, prioritize further applications by what they would uncover beyond these two workflows.
