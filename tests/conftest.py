"""The expected dates were recorded in Berlin; Windows cannot switch the zone of a process."""

import os
import time

import pytest

os.environ["TZ"] = "Europe/Berlin"
if hasattr(time, "tzset"):
    time.tzset()

in_berlin = pytest.mark.skipif(
    not hasattr(time, "tzset"), reason="Windows cannot change its time zone for one process"
)
