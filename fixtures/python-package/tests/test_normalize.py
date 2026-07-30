from eval_package import normalize_name


def test_normalizes_spacing_and_case() -> None:
    assert normalize_name("  Agentic   KIT ") == "agentic kit"
