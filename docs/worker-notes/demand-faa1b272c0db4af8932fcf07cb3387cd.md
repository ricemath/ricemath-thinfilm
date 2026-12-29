I will inspect the CI workflow and changelog entries named by the task.
I will replace the gate image digest only in the intended workflow and add one changelog line.
I will check the diff and run focused workflow/changelog validation available in this checkout.
The workflow and changelog edits are complete; focused assertions passed and `git diff --check` passed.
The release workflow matches the base exactly; the old digest search found no repository occurrence.
No full gate was run because the task budget explicitly limits this session to focused checks.
Final check complete; handing off the two-file change with the work note.
