.PHONY: doctor bootstrap verify architecture

doctor:
	./scripts/agent-doctor

bootstrap:
	./scripts/bootstrap

verify:
	./scripts/verify

architecture:
	./scripts/check-architecture
