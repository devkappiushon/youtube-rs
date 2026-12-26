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

    @patch("notify.audience")
    @patch("notify.getpass.getpass", return_value="abcd efgh ijkl mnop")
    @patch("notify.smtplib.SMTP_SSL")
    @patch("sys.argv", ["notify.py", "beta", "--test-self"])
    def test_self_never_reads_d1(self, smtp, password, audience):
        with patch.dict("os.environ", {}, clear=True):
            notify.main()
        audience.assert_not_called()
        smtp.return_value.__enter__.return_value.login.assert_called_once_with(notify.SENDER, "abcdefghijklmnop")
        self.assertEqual(smtp.call_args.args, ("smtp.gmail.com", 465))
        mail = smtp.return_value.__enter__.return_value.send_message.call_args.args[0]
        self.assertEqual(mail["To"], notify.SENDER)
        self.assertTrue(mail["Subject"].startswith("[Test]"))
        self.assertNotIn("Bcc", mail)

    @patch("notify.audience")
    @patch("notify.connection")
    @patch("sys.argv", ["notify.py", "launch", "--check-smtp"])
    def test_probe_skips_login_and_delivery(self, connect, audience):
        server = connect.return_value.__enter__.return_value
        server.ehlo.return_value = (250, b"OK")
        server.sock.version.return_value = "TLSv1.3"
        notify.main()
        audience.assert_not_called()
        server.login.assert_not_called()
        server.send_message.assert_not_called()

    @patch("notify.getpass.getpass", return_value="too-short")
    @patch("notify.connection")
    @patch("sys.argv", ["notify.py", "beta", "--test-self"])
    def test_bad_app_password_stays_local(self, connect, prompt):
        with patch.dict("os.environ", {}, clear=True), self.assertRaises(SystemExit):
            notify.main()
        connect.assert_not_called()

    def test_self_messages_never_announce_a_real_release(self):
        for topic in notify.CHANNELS:
            mail = notify.message(topic, None, notify.SENDER, notify.SENDER, test=True)
            self.assertIn("[Test]", mail["Subject"])
            self.assertIn("private delivery test", mail.get_content())
            self.assertNotIn("/releases/tag/", mail.get_content())
            self.assertTrue(mail["Message-ID"])

    @patch("sys.argv", ["notify.py", "beta", "--test-self"])
    @patch("notify.password", return_value="test")
    @patch.dict("os.environ", {}, clear=True)
    @patch("notify.smtplib.SMTP")
    @patch("notify.smtplib.SMTP_SSL")
    def test_disconnect_before_send_uses_starttls(self, tls, alternate, prompt):
        tls.side_effect = notify.smtplib.SMTPServerDisconnected()
        notify.main()
        alternate.assert_called_once_with(notify.SMTP_HOST, 587, timeout=30)
        alternate.return_value.starttls.assert_called_once()
        alternate.return_value.__enter__.return_value.send_message.assert_called_once()

    @patch("sys.argv", ["notify.py", "beta", "--test-self"])
    @patch("notify.password", return_value="test")
    @patch("notify.connection")
    def test_disconnect_during_send_does_not_duplicate(self, connect, prompt):
        server = connect.return_value.__enter__.return_value
        server.send_message.side_effect = notify.smtplib.SMTPServerDisconnected()
        with self.assertRaisesRegex(SystemExit, "during delivery"):
            notify.main()
        connect.assert_called_once()
