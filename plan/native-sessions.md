# W11.7 · Where practice code runs

[Browser milestone](v0.11.md) · [Practice source](../playground/site/) · [Privacy regression](../tests/native_privacy.py)

## Decision for the development kit

Keep the default static playground anonymous. Use the local compiler for native work. Keep the existing link to GitHub Codespaces as a separate, user-initiated option. Defer a Jaba-hosted native service. A hosted build of an arbitrary project could run foreign code, read private files or spend someone else's money. There is no provisioned Jaba runner, billing arrangement, operator, or service privacy agreement.

### What a learner does

1. Practice with invented records. The page downloads the editor, vocabulary, lessons and WebAssembly module. The hosting provider can receive ordinary request metadata such as IP address and page path. Anyone who can read the browser profile or run script on its origin may be able to read saved drafts. This matters on a shared school computer. Use a separate temporary browser profile when appropriate.
2. Run locally in the page. Each request has a fresh worker and a WebAssembly instance with no host imports. Files are virtual. The current limits include 32 files, 64 KiB of project text, 64 KiB each for input and output, 64 MiB of WebAssembly memory, 200,000 steps, 96 frames and three seconds. A stopped program does not erase the draft.
3. For native work choose **Download project ZIP**. Inspect every file before running or sharing. The archive contains the manifest, source modules, input in `stdin.txt` and project data files. It can contain sensitive text even when the current editor looks empty. Remove secrets and use synthetic data. A single-file download omits other modules, input and data.
4. Extract a trusted archive into an empty local folder. In `practice`, run `jaba wagora` then `jaba wachalawa < stdin.txt` in a shell with input redirection. Use `jaba wachalawa` for interactive input. Native code inherits the user's access. Use an isolated host for untrusted projects. Provider availability depends on local libraries and hardware.
5. Reset each edited lesson before leaving a shared machine. Check saved copies in Downloads and any synced folders separately. Browser storage may be evicted, blocked, or cleared. Keep a verified private backup of work you want to retain.

Opening Codespaces visits GitHub. It does not transfer the draft. Sign-in, repository access, network and a compatible plan are required there. Review the repository revision and container configuration before creation. Check the billing owner, included quota, storage costs, forwarded port visibility and GitHub's retention rules. Upload only a reviewed archive by an explicit action. Keep ports private, export work you need, stop compute and delete the workspace when finished. Stopped workspaces can still consume paid storage. Local export remains available if access or budget runs out.

## Conditions for reconsidering a managed runner

These are proposed launch requirements. None is a promise about GitHub or an implemented service.

| Boundary | Required behavior and acceptance exercise |
| --- | --- |
| Consent and identity | Anonymous static practice stays independent. Require a separate opt-in sign-in with short-lived session credentials, a project file and input preview, destination and cost disclosure, and explicit permission per transfer. Test cancellation and expiry with zero bytes of project data sent. Never embed a password, service key or provider token in static assets. |
| Isolation | Give each job a fresh unprivileged disposable VM. Pin the toolchain and offline dependencies. Deny outbound network, privileged devices, host mounts, shared writable caches, metadata access and inbound ports. Test that a second job cannot read the first job's files and that failures leave the static draft intact. |
| Bounds and cost | Start trials with one concurrent job per account, 1 CPU, 512 MiB RAM, 128 MiB writable disk, 64 processes, 60 seconds per build and run combined, 1 MiB each of input archive and output, and ten jobs per day. Validate file count, paths and expanded size independently. Measure whether the reference project fits before accepting these values. Require a funded hard global cap and rate limiting. Reject over-budget work before upload with a local export option. No automatic paid overage. |
| Storage and teardown | Keep project data only in job-local temporary storage. Stream output to that session only. Cancel, timeout, disconnect and completion must terminate the entire job and destroy its storage. Inject worker failures, verify cleanup by an independent reaper within five minutes, and suspend new jobs if deletion fails. No project backups or payload logs. |
| Privacy and operations | Before trials identify the operator, permitted regions, school and minor consent rules, incident contact, deletion process, and maximum retention of minimal abuse and billing metadata. Audit log redaction for source, paths, stdin, output and credentials. Obtain owner approval for the provider, cost ceiling and publication. Require an independent isolation review and rehearse shutdown. |

## Repeatable evidence

Build with `scripts/playground.sh`, then run `python tests/native_privacy.py` with Playwright and Chromium. A fresh profile uses a loopback server. The test restricts HTTP requests to known static reads and rejects WebSockets. It edits a marked program, adds input and a data file, reloads, runs, examines the ZIP byte for byte, checks the fixed external link without following it, resets and reloads. This covers the tested path with service workers disabled. Recheck offline caching separately under W11.5. It does not audit a live host, third-party account, extension or other program on the same origin.
