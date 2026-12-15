Port the public stack API to the existing generic Ada library.
Read the repository plan, Rust definition, and existing Ada test conventions first.
Add failing fixture and behavior tests before implementing the package.
Keep changes in Ada plus this required work record; run focused tests and the project gate.
Added replay tests for all nine stack functions; first build must fail because the Ada stack package does not exist. Layer/profile fixtures require their own replay files.
