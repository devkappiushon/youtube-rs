"""One beta invitation and one launch notice per opted-in address. Preview by default."""
import argparse
from contextlib import closing
from email.message import EmailMessage
from email.utils import formatdate, make_msgid
import getpass
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import smtplib
import sqlite3
import ssl
import subprocess
from urllib.request import Request, urlopen

SITE = "https://youtube-rs.gettarane.workers.dev"
REPO = "https://github.com/manish0467/youtube-rs"
SENDER = "alenboshdev@gmail.com"
SMTP_HOST = "smtp.gmail.com"
CHANNELS = {"beta": "beta", "launch": "stable"}


def release_info(url):
    request = Request(url, headers={"User-Agent": "Rsht-Notifications/1.0", "Accept": "application/json"})
    with urlopen(request, timeout=15) as response:
        return json.load(response)


def supported_email(email):
    """Keep in sync with the Worker, including for older D1 rows."""
    local, _, domain = email.partition("@")
    if len(email) > 254 or len(local) > 64 or not all(
        re.fullmatch(r"[a-z0-9!#$%&'*+/=?^_`{|}~-]+", part) for part in local.split(".")
    ):
        return False
    labels = domain.split(".")
    return len(labels) >= 2 and not labels[-1].isdigit() and all(
        re.fullmatch(r"[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?", label) for label in labels
    )


def selection(topic, *, count_only):
    if topic not in CHANNELS:
        raise ValueError("Unknown audience")
    columns = "COUNT(*) AS total" if count_only else "email"
    query = f"SELECT {columns} FROM waitlist WHERE {topic}=1"
    executable = os.getenv("WRANGLER") or shutil.which("wrangler")
    command = [executable] if executable else ["npx", "--offline", "--yes", "wrangler@4.173.1"]
    result = subprocess.run(
        [*command, "d1", "execute", "youtube-rs-waitlist",
         "--remote", "--json", "--command", query],
        cwd=Path(__file__).parent, check=True, capture_output=True, text=True, timeout=45,
    )
    return json.loads(result.stdout)[0]["results"]


def audience(topic):
    rows = selection(topic, count_only=False)
    addresses = {row["email"].strip().lower() for row in rows}
    recipients = sorted(a for a in addresses if supported_email(a))
    if len(recipients) != len(addresses):
        print(f"Excluded {len(addresses) - len(recipients)} unsupported addresses. Review them in D1.")
    return recipients


def message(topic, tag, sender, recipient, *, test=False):
    mail = EmailMessage()
    mail["Date"] = formatdate(localtime=True)
    mail["Message-ID"] = make_msgid(domain=sender.rsplit("@", 1)[-1])
    mail["From"] = sender
    mail["To"] = recipient
    mail["List-Unsubscribe"] = f"<mailto:{sender}?subject=Unsubscribe>"
    title = "You're invited to try the Rsht beta" if topic == "beta" else "Rsht is available"
    if test:
        mail["Subject"] = f"[Test] Rsht {topic} notification"
        mail.set_content(
            "This is a private delivery test. No subscriber list was read.\n\n"
            f"Sample subject — {title}\n"
            f"Release page — {SITE}/#release\n\n"
            "Check that this reached the correct inbox and that Reply opens the maintainer address."
        )
    else:
        mail["Subject"] = f"{title} ({tag})"
        mail.set_content(
            f"{title}. Rsht was previously called youtube-rs.\n\nChoose a desktop package and verify its checksum at\n"
            f"{REPO}/releases/tag/{tag}\n\n"
            f"Installation help and source code are available at {SITE}/#release.\n\n"
            "This address was submitted for this update on the Rsht (youtube-rs) website. "
            "Reply with Unsubscribe to leave the list."
        )
    return mail


def notify(topic, tag, addresses, db, smtp, sender):
    # Reserve before sending. An interrupted SMTP session may already have delivered.
    db.execute("CREATE TABLE IF NOT EXISTS receipts(topic TEXT, recipient_hash TEXT, "
               "tag TEXT, state TEXT, PRIMARY KEY(topic, recipient_hash))")
    sent = 0
    for address in addresses:
        key = hashlib.sha256(address.encode()).hexdigest()
        with db:
            claimed = db.execute("INSERT OR IGNORE INTO receipts VALUES(?,?,?,'pending')",
                                 (topic, key, tag)).rowcount
        if not claimed:
            continue
        smtp.send_message(message(topic, tag, sender, address))
        with db:
            db.execute("UPDATE receipts SET state='sent' WHERE topic=? AND recipient_hash=?",
                       (topic, key))
        sent += 1
    return sent


def connection(*, starttls=False):
    if starttls:
        server = smtplib.SMTP(SMTP_HOST, 587, timeout=30)
        try:
            server.starttls(context=ssl.create_default_context())
        except Exception:
            server.close()
            raise
        return server
    return smtplib.SMTP_SSL(os.getenv("SMTP_HOST", SMTP_HOST), 465,
                            context=ssl.create_default_context(), timeout=30)


def password():
    if os.getenv("SMTP_HOST", SMTP_HOST).lower() != SMTP_HOST:
        return getpass.getpass("SMTP password: ")
    value = getpass.getpass("Gmail app password (16 characters, separate from your Google password): ")
    value = value.replace(" ", "")
    if len(value) != 16 or not value.isascii() or not value.isalnum():
        raise SystemExit("Create a Gmail app password at https://myaccount.google.com/apppasswords")
    return value


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("topic", choices=CHANNELS)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check-smtp", action="store_true",
                      help="Verify TLS and SMTP authentication support without logging in or sending")
    mode.add_argument("--test-self", action="store_true",
                      help="Send a test only to the maintainer, without reading D1")
    mode.add_argument("--send", metavar="PUBLIC_TAG", help="Send only for this exact published version")
    args = parser.parse_args()
    sender = os.getenv("SMTP_FROM", SENDER)
    if args.check_smtp:
        with connection() as smtp:
            status, _ = smtp.ehlo()
            if status != 250 or not smtp.has_extn("auth"):
                raise SystemExit("SMTP authentication unavailable.")
            print(f"{smtp.sock.version()} verified. SMTP authentication available. No login or delivery attempted.")
        return
    if args.test_self:
        secret = password()
        mail = message(args.topic, None, sender, SENDER, test=True)
        gmail = os.getenv("SMTP_HOST", SMTP_HOST).lower() == SMTP_HOST
        for starttls in ([False, True] if gmail else [False]):
            stage = "connecting"
            try:
                with (connection(starttls=True) if starttls else connection()) as smtp:
                    stage = "logging in"
                    smtp.login(os.getenv("SMTP_USER", sender), secret)
                    stage = "sending"
                    smtp.send_message(mail)
                    stage = "accepted"
                break
            except (smtplib.SMTPServerDisconnected, ConnectionError, TimeoutError):
                if stage == "accepted":
                    break
                if stage == "sending":
                    raise SystemExit("Disconnected during delivery. Check Inbox and Spam before retrying.") from None
                if not gmail or starttls:
                    raise SystemExit(f"Disconnected while {stage}. No message sent.") from None
                print(f"Disconnected while {stage}. Retrying with Gmail STARTTLS on port 587.")
        print(f"SMTP accepted the test for {SENDER}. Check the inbox and spam folder.")
        return
    if not args.send:
        total = selection(args.topic, count_only=True)[0]["total"]
        print(f"{total} opted in for {args.topic} before address and duplicate filtering.")
        return
    channel = CHANNELS[args.topic]
    release = release_info(f"{SITE}/api/latest?channel={channel}")
    if not release or release["tag"] != args.send or release["prerelease"] != (channel == "beta"):
        raise SystemExit("The website does not offer this tag on the requested channel.")
    public = release_info(f"https://api.github.com/repos/manish0467/youtube-rs/releases/tags/{args.send}")
    if public["draft"] or public["prerelease"] != release["prerelease"] or public["tag_name"] != args.send:
        raise SystemExit("Check the public GitHub release.")
    addresses = audience(args.topic)
    print(f"{len(addresses)} eligible for {args.topic} before duplicate filtering.")
    if not addresses:
        return
    print(message(args.topic, args.send, sender, "preview@example.org").get_body().get_content())
    if input("Type the release tag to send individual emails: ") != args.send:
        raise SystemExit("Canceled")
    folder = Path.home() / ".local/state/youtube-rs-mail"
    folder.mkdir(mode=0o700, parents=True, exist_ok=True)
    secret = password()
    with connection() as smtp:
        smtp.login(os.getenv("SMTP_USER", sender), secret)
        with closing(sqlite3.connect(folder / "receipts.sqlite3")) as db:
            count = notify(args.topic, args.send, addresses, db, smtp, sender)
    print(f"Sent {count} messages. Skipped {len(addresses)-count} existing receipts.")


if __name__ == "__main__":
    try:
        main()
    except smtplib.SMTPAuthenticationError:
        raise SystemExit("Login failed. Check the sender account and app password. No messages sent.") from None
    except (OSError, subprocess.SubprocessError, sqlite3.Error, ValueError, KeyError) as error:
        raise SystemExit(f"{type(error).__name__}. Check configuration and pending receipts before retrying.") from None
