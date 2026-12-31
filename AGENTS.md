# Working on Jaba

Read [the delivery board and live claims](plan/to-1.0.md) on the latest remote `main` before starting or resuming implementation. Follow its verification rules and the linked milestone checklist. The checklist records acceptance. A claim only coordinates work.

## Working alongside other sessions

1. Check local changes, recent commits, open PRs and remote branches as well as the table. Preserve unpublished work. Use a separate checkout or worktree per session. Verify the authenticated GitHub login, author and committer all map to `hassanraza-ai` before any commit or push. Stop if uncertain.
2. Pick one independent scope. Use a short unique session label (not an account name or secret). Add or take a Ready row on the board, mark it Active, and record the base SHA, files or interfaces, next check and a UTC check-in time. Mark the milestone item in progress if needed. Publish the claim on main before editing implementation files. Re-read remote main to confirm your claim. If publication is unavailable, report that the work is unclaimed.
3. Treat overlapping files and shared interfaces as conflicts even for different task IDs. Split work by agreement or take an independent task. For concurrent board edits, preserve other rows. Use a fast-forward push or a file update conditional on the latest blob SHA. On rejection, fetch again, reconsider conflicts and reapply only your change. Never force push.
4. At each useful checkpoint, publish the work revision or branch, checks run, failures and exact next step. Refresh the check-in time before it passes. Keep partial work off main if it would break the build. Never rely solely on chat or a local checkout for recovery.
5. If interrupted, mark the row Paused or Blocked when possible. An overdue check-in signals a review, not automatic transfer. Check the referenced work, newer commits and PRs. Confirm release with the other session or owner if activity is unclear. On handoff keep the evidence and mark Ready. Recheck ownership before integrating.
6. After integration, record the proof and limits in the milestone, update the board stage if needed and remove only your finished claim. Leave a parent item open until all its acceptance checks pass. Follow the board's owner decisions on participant testing and publication.
