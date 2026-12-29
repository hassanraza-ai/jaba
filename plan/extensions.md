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

## Developed evaluations · v0.6

Use the [lab guide](../docs/development.md#optional-library-lab) to reproduce each command. [Provider tests](../tests/lab.py) run offline after installation. The [window test](../tests/devices.py) uses a private X display. Only the explicit loopback demo listens for requests. No hosted services or IDE are required. The verified baseline is Linux x86-64 with CPython 3.12. Other platforms need their own provider checks.

Direct installed sizes below use the Python distributions' file records and Debian installed-size metadata. They exclude shared dependencies, caches, interpreter, fonts and test tools. The Python standard library is included with the interpreter under the PSF license. Keep adapters optional and rerun the examples before updating each pinned provider.

| Candidate | Provider, direct size and upstream license | Evidence and maintenance decision |
| --- | --- | --- |
| Cryptography | Python hmac and hashlib, no extra wheel | Matched the complete [RFC 4231 test case 1](https://www.rfc-editor.org/rfc/rfc4231.html#section-4.2) digest. Use a maintained provider for message authentication. Keep key management outside this example. |
| Science | NumPy 2.3.5, 54.78 MiB, BSD-3-Clause plus bundled notices | Native dot product 11 matched the first cell of the provider product. A ragged input gave a Pashto error. Prefer the small native loop for short vectors and the adapter for matrices. Review wheel dependencies for each architecture. |
| Reports | Pillow 13.0.0, 19.45 MiB, MIT-CMU plus bundled codecs. XlsxWriter 3.2.9, 0.81 MiB, BSD-2-Clause | Rendered the PDF with Poppler, inspected joined Pashto glyphs and checked the name and total regions. Verified cell order, right-to-left layout, SUM formula and cached 39 with openpyxl 3.1.5. Keep native PNG charts for simple summaries. PDF text here is rasterized. Preserve RAQM and font support in provider upgrades. |
| Web | Standard Python HTTP server and form parser, no extra wheel | Native Jaba URL and HTTP calls sent حسن & عمر. Parsed a JSON greeting and a 422 response with a name-field error. The native server handles simple read-only replies. This one-submission local example adds a form template and POST routing. Use a maintained application server for deployment. |
| Desktop GUI | GTK 3 and PyGObject, about 10.56 MiB together on the test host, LGPL family | The [form](../examples/window/src/main.jaba) accepted Latin input with Pashto completion and keyboard submission. Retain native headless drawing for batch use. Check GTK accessibility and platform packages when upgrading. |
| Vision | Same Pillow wheel as reports | Read the local 900 × 680 RGB page, converted to grayscale and reopened the output. Use the core PNG module for pixel queries. Retain the optional adapter for JPEG and conversion, with image-size limits. |
| Machine learning | ONNX Runtime 1.32.0 CPU, 72.17 MiB, MIT plus NumPy | Loaded a [saved model](../examples/lab/mean.onnx.b64) and obtained 13.5. Rejected shape [1,1] with the required [1,2] and reported a missing runtime in an empty environment. Native arithmetic suffices for this example's mean. The adapter demonstrates external inference. Rebuild the model only with the [training script](../examples/lab/train.py) and ONNX 1.24.0. Check operator support before changing models. |

The examples import providers from the selected interpreter. Jaba does not redistribute the installed provider wheels. Run `scripts/lab.sh` with Poppler utilities, Noto Naskh Arabic, openpyxl and the [lab requirements](../examples/lab/requirements.txt) available. Run `scripts/devices.sh` separately for the GUI.
