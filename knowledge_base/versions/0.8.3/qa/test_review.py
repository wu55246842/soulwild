"""Temporary synthetic inputs only. Never create or modify an endurance log."""
import datetime as dt
import unittest
from endurance_review import audit

class ReviewTests(unittest.TestCase):
    def setUp(self):
        self.events=[]
        def event(seconds,stage,**fields):
            timestamp=dt.datetime.fromtimestamp(seconds,dt.timezone.utc).isoformat()
            self.events.append(dict(time=timestamp,stage=stage,**fields))
        event(0,"start",engine="fixture")
        for i in range(289):
            event(300*i,"sample",step=i,pid=7,tick=3*i,saved=True,cloudCalls=0,
                bytes=5555,speed=[1,3,8][i%3],history=24,shipped=i,jobs=2*i,surveys=6,
                rescues=3,quests=[3,3,3],boards=5,guildDays=2,guildGold=300,kept=1,accepted=1)
            if i%12==11:event(300*i+2,"reloaded",step=i,pid=7,tick=i*3,calls=0)
        event(86402,"cold-reload",calls=0,events=24,matched=True,tick=864)
        event(86404,"pass")
    def review(self):
        return audit(self.events,"fixture",86405)
    def test_never_approve(self):
        row=self.review()
        self.assertEqual(row["status"],"needs-review")
        self.assertFalse(row["releaseApproved"])
        self.assertEqual(row["reloads"],24)
    def test_memory(self):
        for r in self.events:
            if r["stage"]=="sample":r["bytes"]+=r["step"]
        self.assertTrue(self.review()["sixRisingHours"])
    def test_tampered(self):
        self.events[1].update(cloudCalls=1)
        self.events[5].update(pid=8)
        self.events[-2].update(matched=False)
        self.events.pop(13)
        self.assertEqual(len(self.review()["issues"]),4)
    def test_live_and_stale(self):
        self.events=self.events[:13]
        self.assertEqual(audit(self.events,"fixture",3301)["status"],"in-progress")
        self.assertIn("stale observations",self.review()["issues"])
    def test_missing(self):
        self.events.pop(3)
        self.assertIn("sampling gap",self.review()["issues"])
    def test_different_binary(self):
        with self.assertRaises(ValueError):audit(self.events,"wrong",86405)
if __name__=="__main__":unittest.main()
