"""Synthetic fixtures stay in memory. No device results are written."""
import csv
import io
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import xml.etree.ElementTree as et

from frames_089 import ENGINE, COLUMNS, SCENES, analyze, compare, svg, stats


def fixture():
    return ('\n'.join([COLUMNS]+[
        f'A,{ENGINE},SIM,1920,1080,1,{scene},{i+1},{ts}'
        for scene in SCENES for i,ts in enumerate([100,116,133,164,229])])+'\n').encode()


def devices():
    raw = (Path(__file__).parent.parent/'field-089/devices.csv').read_bytes()
    data = csv.DictReader(io.StringIO(raw.decode('utf-8-sig')))
    fields = data.fieldnames
    rows = [{'device':'A','resolution':'1920x1080','capture_tool':'synthetic','capture_interval':'fixture',
             'median_ms':'24','p95_ms':'65','p99_ms':'65','worst_ms':'65','frame_trace':'SIM',
             'evidence':'FAKE'}, {'device':'B'}]
    stream = io.StringIO()
    out = csv.DictWriter(stream,fieldnames=fields)
    out.writeheader()
    out.writerows(rows)
    return stream.getvalue().encode()


class FrameTest(unittest.TestCase):
    def test_quantiles(self):
        s = stats(list(range(1,101)))
        self.assertEqual([s[k] for k in ('median_ms','p95_ms','p99_ms','worst_ms')],[50.5,95,99,100])
        self.assertEqual(stats(list(range(1,6)))['median_ms'],3)

    def test_isolation(self):
        report,series = analyze(fixture())
        self.assertEqual(report['pooled']['intervals'],12)
        self.assertEqual(report['pooled']['duration_ms'],387)
        self.assertEqual(report['pooled']['over_50_ms'],3)
        self.assertEqual(report['segments']['storm']['worst_interval'],4)
        self.assertFalse(report['releaseApproved'])
        self.assertEqual(len(et.fromstring(svg(report,series)).findall('.//{*}path')),15)

    def test_invalid(self):
        for a,b in [('A,','B,'),(ENGINE,'old'),('SIM','<script>'),('1920','1280'),('1080','720'),
                    ('1,travel','8,travel'),('travel,2','travel,3'),('travel,2','travel,1'),
                    ('travel','journal'),('116','100'),('116','95'),('116','nan'),('116','inf'),
                    ('116','-5'),('116','1e11'),('frame,','scene,')]:
            with self.subTest(a=a,b=b),self.assertRaises(ValueError):
                analyze(fixture().replace(a.encode(),b.encode(),1))
        with self.assertRaises(ValueError):
            analyze(b'\n'.join(fixture().splitlines()[:-5]))

    def test_comparison(self):
        report,_ = analyze(fixture())
        compare(report,devices())
        self.assertTrue(report['summaryMatches'])
        for a,b in [('SIM','OTHER'),('1920','1280'),('24','25'),('65','0'),('FAKE',''),('median_ms','p95_ms')]:
            with self.subTest(a=a,b=b),self.assertRaises(ValueError):
                compare(analyze(fixture())[0],devices().replace(a.encode(),b.encode(),1))

    def test_cli_exclusive(self):
        with tempfile.TemporaryDirectory(prefix='sw-synthetic-') as tmp:
            base = Path(tmp)
            path = base/'input.csv'
            path.write_bytes(fixture())
            output = base/'plot.svg'
            args = [sys.executable,'-B',str(Path(__file__).with_name('frames_089.py')),str(path),'--svg',str(output)]
            self.assertEqual(subprocess.run(args,capture_output=True).returncode,0)
            before = output.read_bytes()
            self.assertEqual(subprocess.run(args,capture_output=True).returncode,2)
            self.assertEqual(before,output.read_bytes())
            self.assertEqual(path.read_bytes(),fixture())


if __name__=='__main__':
    unittest.main()
