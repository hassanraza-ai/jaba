# Optional libraries

[Plan](../PLAN.md) · [Standard library](stdlib.md) · [Package manager](packages.md) · [Language bridges](interop.md)

**Approved for exploration.** Assess official packages for specialized workflows. The aim is to keep a small console application easy to build while letting a larger project add the features it needs.

| Area | Candidate first capability | Review case |
| --- | --- | --- |
| Cryptography | Safe wrappers around established libraries for high-level operations | Verify interoperability with the provider's published functional test vectors. |
| Scientific computing | Vectors, matrices and numerical operations | Explain a dimension mismatch in Pashto. |
| PDF and spreadsheets | Create reports with tables, headings and formulas | Open a class report and verify Pashto shaping, cell order and numeric totals. |
| Web applications | Routing, forms, templates and JSON responses over the proposed HTTP library | Submit a Pashto name and display a field-specific validation error. |
| Desktop GUI | Windows, controls, keyboard navigation and right-to-left layout | Complete a form with a Latin keyboard and Pashto completion. |
| Computer vision | Image conversion and analysis through existing providers | Read a local image and report its dimensions and pixel format. |
| Machine learning | Load an existing model and run inference | Explain an input shape mismatch and report a missing runtime. |

## Package review

For each candidate, compare a native Jaba implementation with an existing library adapter where appropriate. Document supported platforms, installation size, dependencies, licensing, maintenance, offline behavior and one example a beginner can reproduce. Avoid duplicating the core library's basic graphics, HTTP and arithmetic functions. Keep backend-specific dependencies isolated from unrelated projects.
