"""Show live Rsht sessions and, when available, private D1 usage history."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from urllib.request import Request, urlopen


def live_count():
    try:
        request = Request("https://youtube-rs.gettarane.workers.dev/api/presence",
                          headers={"User-Agent": "Rsht-Usage/1.0"})
        with urlopen(request, timeout=8) as response:
            count = json.load(response)["count"]
            if type(count) is int and count >= 0:
                return count
    except (OSError, ValueError, KeyError, TypeError):
        pass
    return None


def history():
    query = Path(__file__).with_suffix(".sql").read_text(encoding="utf-8")
    executable = os.getenv("WRANGLER") or shutil.which("wrangler")
    command = [executable] if executable else ["npx", "--yes", "wrangler@4.173.1"]
    result = subprocess.run(
        [*command, "d1", "execute", "youtube-rs-waitlist",
         "--remote", "--json", "--command", query],
        cwd=Path(__file__).parent, capture_output=True, text=True, timeout=45)
    if result.returncode:
        # Wrangler can return structured errors on stdout. Never echo raw logs.
        error = (result.stdout + result.stderr).lower()
        if "no such table" in error and ("usage_daily" in error or "usage_installations" in error):
            return None
        if any(key in error for key in ("authentication", "unauthorized", "login", "api token", "permission")):
            raise RuntimeError("Check your Wrangler login and D1 access to youtube-rs-waitlist.")
        if "npm error" in error:
            raise RuntimeError("npx could not start Wrangler. Check npm connectivity or set WRANGLER to its path.")
        raise RuntimeError(f"Wrangler exited with code {result.returncode}. Check site/usage.sql in the D1 console.")
    rows = json.loads(result.stdout)[0]["results"]
    if not isinstance(rows, list) or not rows:
        raise ValueError("Empty report")
    return rows


def main():
    live = live_count()
    label = "unavailable" if live is None else f"{live:,}"
    print(f"Rsht  /  Live sessions: {label}  /  opt-in estimates", flush=True)
    if "--live" in sys.argv[1:]:
        return int(live is None)
    try:
        rows = history()
        if rows is None:
            print("Usage history is pending the analytics rollout. The D1 usage tables are not installed yet.")
            return int(live is None)
        section = None
        for row in rows:
            if row["section"] != section:
                section = row["section"]
                print(f"\n{section}")
            print(f'  {row["metric"]:<32} {row["value"]:>9,}')
    except subprocess.TimeoutExpired:
        print("Usage history unavailable. Wrangler timed out.", file=sys.stderr)
    except OSError as exc:
        print(f"Unable to open {exc.filename or 'the report'}. Check usage.sql and Wrangler or npx.", file=sys.stderr)
    except RuntimeError as exc:
        print(exc, file=sys.stderr)
    except (ValueError, KeyError, IndexError, TypeError):
        print("Unexpected D1 response. Check site/usage.sql in the D1 console.", file=sys.stderr)
    else:
        return 0
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
