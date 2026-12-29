import time


# @@review start: Calls a function again when it fails
# @@voice The wait doubles after each failure, so a service that is down
# is not hammered, and the last error is raised once the tries run out.
def retry(call, tries=3, wait=0.5):
    for attempt in range(tries):
        try:
            return call()
        except OSError:
            if attempt == tries - 1:
                raise
            # @@voice Only network errors are retried; any other error is a bug and goes up at once.
            time.sleep(wait * 2**attempt)
# @@review end
