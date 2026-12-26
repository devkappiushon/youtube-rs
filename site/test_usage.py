import io
import unittest
from unittest.mock import patch

import usage


@patch("usage.subprocess.run")
@patch("usage.urlopen")
class TestUsage(unittest.TestCase):
    @patch("sys.argv", ["usage.py", "--live"])
    def test_live_only(self, fetch, run):
        fetch.return_value = io.BytesIO(b'{"count":0}')
        with patch("sys.stdout", new_callable=io.StringIO) as output:
            self.assertEqual(usage.main(), 0)
        self.assertIn("Live sessions: 0", output.getvalue())
        self.assertEqual(fetch.call_args.args[0].get_header("User-agent"), "Rsht-Usage/1.0")
        run.assert_not_called()

    def test_no_tables(self, fetch, run):
        fetch.return_value = io.BytesIO(b'{"count":3}')
        run.return_value.returncode = 1
        run.return_value.stdout = '{"error":{"text":"no such table: usage_daily"}}'
        run.return_value.stderr = ""
        with patch("sys.stdout", new_callable=io.StringIO) as output:
            self.assertEqual(usage.main(), 0)
        self.assertIn("Live sessions: 3", output.getvalue())
        self.assertIn("pending", output.getvalue())

    def test_history_survives_live_outage(self, fetch, run):
        fetch.side_effect = OSError()
        run.return_value.returncode = 0
        run.return_value.stdout = '[{"results":[{"section":"Summary","metric":"Active today","value":2}]}]'
        with patch("sys.stdout", new_callable=io.StringIO) as output:
            self.assertEqual(usage.main(), 0)
        self.assertIn("unavailable", output.getvalue())
        self.assertIn("Active today", output.getvalue())
