import unittest

from tools.compare_benchmarks import compare, parse_sample


class BenchmarkTests(unittest.TestCase):
    def test_sample_validation(self):
        self.assertEqual(parse_sample("decimal\t250.5\n"), {"decimal": 250.5})
        for value in (
            "",
            "decimal\tNaN",
            "decimal\tInf",
            "decimal\t0",
            "decimal\t-1",
            "decimal\t1\ndecimal\t2",
            "bad | name\t1",
            "decimal\t1\textra",
        ):
            with self.subTest(value=value), self.assertRaises(ValueError):
                parse_sample(value)

    def test_stable_measurements(self):
        baseline = [{"decimal": 500.0}] * 7
        current = [{"decimal": 530.0}] * 7
        row = compare(baseline, current)[0]
        self.assertFalse(row["regression"])
        self.assertAlmostEqual(row["ratio"], 1.06)

    def test_consistent_material_slowdown_is_reported(self):
        base = [{"decimal": 500.0}] * 7
        candidate = [{"decimal": 700.0}] * 5 + [{"decimal": 520.0}] * 2
        result = compare(base, candidate)[0]
        self.assertTrue(result["regression"])
        self.assertEqual(result["slow_pairs"], 5)

    def test_relative_and_absolute_thresholds_both_matter(self):
        for base, candidate in [(20.0, 40.0), (1000.0, 1100.0)]:
            with self.subTest(base=base):
                self.assertFalse(
                    compare([{"decimal": base}] * 7, [{"decimal": candidate}] * 7)[0][
                        "regression"
                    ]
                )

    def test_isolated_outliers_are_not_regression(self):
        result = compare(
            [{"decimal": 500.0}] * 7,
            [{"decimal": 500.0}] * 4 + [{"decimal": 3000.0}] * 3,
        )[0]
        self.assertFalse(result["regression"])

    def test_mismatched_measurements_are_rejected(self):
        base = [{"decimal": 500.0}] * 7
        for candidate in (
            [{"other": 500.0}] * 7,
            [{"decimal": 500.0}] * 6,
            [{"decimal": float("nan")}] * 7,
        ):
            with self.subTest(candidate=candidate), self.assertRaises(ValueError):
                compare(base, candidate)
