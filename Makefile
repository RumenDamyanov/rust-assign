.PHONY: test fmt fmt-check lint check quality coverage audit wiki clean help

EXAMPLES := driver_balancing courier_dispatch taxi_fleet shift_roster machine_jobs

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-20s\033[0m %s\n", $$1, $$2}'

test: ## Run the tests and the examples
	cargo test --all-features --all-targets
	@set -e; for example in $(EXAMPLES); do cargo run --quiet --example $$example; done

fmt: ## Format the code
	cargo fmt --all

fmt-check: ## Check formatting
	cargo fmt --all -- --check

lint: ## Run clippy
	cargo clippy --all-targets --all-features -- -D warnings

check: fmt-check lint test ## Format, clippy, tests, and examples

quality: check ## Same gate as check

coverage: ## Write an HTML coverage report
	cargo tarpaulin --all-features --out html --output-dir coverage/
	@echo "Coverage report: coverage/tarpaulin-report.html"

audit: ## Audit dependencies
	cargo audit

wiki: ## Check local wiki pages
	wiki/scripts/update-wiki.sh

clean: ## Remove build and coverage output
	cargo clean
	rm -rf coverage/
