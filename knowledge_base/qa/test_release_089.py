"""In-memory negative controls only. No real campaign, machine or participant data."""
import json,unittest
import test_review
from release_089 import logs
class Checks(unittest.TestCase):
    def setUp(self):
        base=test_review.ReviewTests()
        base.setUp()
        self.rows=base.events
        for row in self.rows:
            if row["stage"]=="sample":
                row.update(event=2 if row["step"]==0 else 25,visits=2,clinic=True,food=[1]*5)
            if "tick" in row:row["tick"]+=95
    def raw(self):
        return b"".join(json.dumps(r).encode()+b"\n" for r in self.rows)
    def check(self):
        return logs(self.raw(),"fixture",86405)
    def test_complete_is_manual_only(self):
        self.assertEqual(self.check()["status"],"manual-review-required")
    def test_joined(self):
        self.rows+=self.rows
        self.assertEqual(self.check()["status"],"incomplete")
    def test_short(self):
        self.rows=self.rows[:23]
        self.assertIn("single complete run required",self.check()["issues"])
    def test_process(self):
        self.rows[3]["pid"]=99
        self.assertIn("process replaced",self.check()["issues"])
    def test_partial(self):
        with self.assertRaises(ValueError):logs(self.raw()[:-1],"fixture",86405)
    def test_mismatch(self):
        with self.assertRaises(ValueError):logs(self.raw(),"foreign",86405)
    def test_trend(self):
        for r in self.rows:
            if r["stage"]=="sample":r["bytes"]+=r["step"]
        self.assertIn("review rising memory",self.check()["issues"])
    def test_no_visits(self):
        self.rows[4]["visits"]=0
        self.assertEqual(self.check()["status"],"incomplete")
    def test_gap(self):
        self.rows.pop(21)
        self.assertIn("sampling gap",self.check()["issues"])
    def test_missing_memory(self):
        self.rows[4]["bytes"]=0
        self.assertEqual(self.check()["status"],"incomplete")
if __name__=="__main__":unittest.main()
