This attempt addresses the generator import diagnostic and function-count budget.
I will inspect existing implementation and reuse oracle helpers where appropriate.
I will preserve fixture outputs and public behavior, then run focused tests and the project gate.
The existing implementation and fixtures are present. The graph index has no symbols; direct inspection identified a redundant direct mpmath import and one-use helpers to fold into callers.
