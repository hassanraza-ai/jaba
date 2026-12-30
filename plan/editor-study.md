# Editor acceptance session

[Editor plan](editor-experience.md) · [Setup instructions](../editors/README.md)

**Pending external testing.** No participants have been contacted. Use this sheet once per volunteer. Ask at least five Pakistani Pashto speakers including two beginners. Include people using Pashto and Latin keyboards. Ask for agreement to observe the tasks and retain anonymous timings. Do not record names, personal code or screen video. Let anyone stop at any point.

## Preparation

Use a disposable profile, a personal test folder and a local preview. Record the exact client, compiler revision, operating system, font, keyboard, input method and assistive technology. Disconnect networking after installation. Start from a blank file. Tell the participant how to get back to the setup card. During timed tasks, note any moderator assistance.

1. Ask the learner to display a greeting and run it. Start a timer as the file opens. Record seconds to the first correct output and whether the learner used the dictionary, a suggestion or direct Pashto.
2. Show the two-line J1001 example from the setup card. Ask what the error means, which token is wrong and how to fix it. Record whether the learner repaired it independently. Ask whether the wording sounds natural in Pakistani Pashto.
3. Ask the learner to enter a quoted Roman name and a comment, dismiss a suggestion, undo a conversion and paste the original text. Confirm punctuation order, selection and unchanged string bytes. Try one composed character using the active input method.
4. Open the school sample, visit the imported definition, step over a call, inspect the mark and stop the session. Confirm another project can still run.
5. With keyboard alone, reopen help, leave completion and navigate to a diagnostic. Repeat with high contrast and large text. With a screen reader user, check pronunciation, status announcements and focus recovery. Record untested modes separately.

## Anonymous result

| Field | Observation |
| --- | --- |
| Client, platform, build, input method | |
| Beginner or experienced | |
| Greeting time and independent success | |
| Typo repair and independent success | |
| Caret, selection, copy and undo | |
| Debugger and interruption | |
| Keyboard and accessibility barriers | |
| Suggested Pashto corrections | |
| Reproduction steps using public examples | |

Report totals for independent first runs within five minutes and independent typo repairs. The target is four of five for each. Report the actual denominator if more people take part. Link reproducible defects to tests, address them, then repeat failed tasks before declaring the gate passed.
