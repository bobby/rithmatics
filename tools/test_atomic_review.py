#!/usr/bin/env python3
"""Offline regressions for fail-closed paid-call bounds; never invokes a worker."""
import unittest
from evaluate_atomic_review import validate_corpus, reserve_worker_pass

class BudgetTests(unittest.TestCase):
    def test_extended_or_duplicate_corpus_is_rejected_before_worker_launch(self):
        cases=[{'case':str(i)} for i in range(9)];labels={str(i):True for i in range(9)}
        validate_corpus(cases,labels)
        for invalid in [cases+[{'case':'extra'}],cases[:-1],cases[:-1]+[cases[0]]]:
            with self.assertRaises(ValueError):validate_corpus(invalid,labels)
    def test_eighteenth_pass_reserves_and_nineteenth_never_launches(self):
        report={'worker_passes_reserved':17}
        reserve_worker_pass(report);self.assertEqual(report['worker_passes_reserved'],18)
        with self.assertRaises(ValueError):reserve_worker_pass(report)
        self.assertEqual(report['worker_passes_reserved'],18)

if __name__=='__main__':unittest.main()
