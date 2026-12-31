step "Lint script: test with a temporary repository, then all languages"
if [ -f tools/lint_test.sh ]; then sh tools/lint_test.sh; fi
sh tools/lint.sh --all
