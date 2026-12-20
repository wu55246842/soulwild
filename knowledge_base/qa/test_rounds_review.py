"""Fault-injected fixtures for the 0.8.6 endurance audit, never recorded as real samples."""
import unittest
from rounds_review import check_samples

class Cases(unittest.TestCase):
    def setUp(self):
        self.rows=[dict(stage="sample",event=2 if i==0 else 25,visits=2,clinic=True,food=[5]*5,
                        tick=95+2000*i,guildGold=10*i,guildDays=i) for i in range(3)]
    def test_reference(self):
        self.assertEqual(check_samples(self.rows),[])
    def test_empty(self):
        self.assertTrue(check_samples([]))
    def test_changed_world(self):
        self.rows[0]["tick"]=4
        self.assertIn("unexpected initial visit checkpoint",check_samples(self.rows))
    def test_lost_roster(self):
        self.rows[1]["visits"]=1
        self.assertIn("clinic or committed shifts missing",check_samples(self.rows))
    def test_missing_clinic(self):
        del self.rows[1]["clinic"]
        self.assertIn("clinic or committed shifts missing",check_samples(self.rows))
    def test_guild_regression(self):
        self.rows[1]["guildGold"]=22
        self.assertIn("guild counters regressed",check_samples(self.rows))
    def test_negative_food(self):
        self.rows[2]["food"][2]=-1
        self.assertIn("invalid food observations",check_samples(self.rows))
if __name__=="__main__":unittest.main()
