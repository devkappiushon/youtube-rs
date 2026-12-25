import sqlite3
import unittest
from unittest.mock import Mock, patch

import notify


class TestMail(unittest.TestCase):
    @patch("notify.subprocess.run")
    def test_preferences(self, run):
        run.return_value.stdout = '[{"results":[{"email":"Tester@example.org"}]}]'
        self.assertEqual(notify.audience("beta"), ["tester@example.org"])
        self.assertIn("WHERE beta=1", run.call_args.args[0][-1])
        notify.audience("launch")
        self.assertIn("WHERE launch=1", run.call_args.args[0][-1])

    @patch("notify.audience", return_value=["test@example.org"])
    @patch("notify.smtplib.SMTP_SSL")
    @patch("sys.argv", ["notify.py", "beta"])
    def test_preview(self, smtp, audience):
        notify.main()
        smtp.assert_not_called()

    def test_send_once_per_topic_even_after_interruption(self):
        with sqlite3.connect(":memory:") as db:
            smtp = Mock()
            args = (["test@example.org"], db, smtp, "sender@example.org")
            self.assertEqual(notify.notify("beta", "v1.0.0-beta.1", *args), 1)
            self.assertEqual(notify.notify("beta", "v1.0.0-beta.2", *args), 0)
            mail = smtp.send_message.call_args.args[0]
            self.assertEqual(mail["To"], "test@example.org")
            self.assertIn("Unsubscribe", mail["List-Unsubscribe"])
            smtp.send_message.side_effect = TimeoutError
            with self.assertRaises(TimeoutError):
                notify.notify("launch", "v1.0.0", *args)
            self.assertEqual(notify.notify("launch", "v1.0.0", *args), 0)
