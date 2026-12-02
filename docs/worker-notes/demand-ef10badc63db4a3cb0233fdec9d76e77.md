I will correct the two reported generator lint findings with a minimal change.
I will preserve the generated ABI and existing gate steps.
I will run the generator check and project gate to verify the change.
Chained the template replacements and changed the export iteration to a tuple; refurb, ruff, and the generated-header check pass. The full gate is running.
Finished: tools/gate.sh exited 0 with GATE GREEN; the C smoke test passed 196 checks and the thumbv7em-none-eabihf no_std static library built successfully. Both reported refurb findings are resolved without changing the generated header.
