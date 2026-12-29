import { cache, fetchUser } from "./store";

// @@review start: Loads the user, using the cache when it can
// @@voice This first looks in the cache, so most calls never touch the network.
// It is the only place that decides when a stored user is good enough.
export async function loadUser(id: string) {
  const hit = cache.get(id);
  if (hit) return hit;
  // @@voice On a miss we go to the network, and store the answer for next time.
  const user = await fetchUser(id);
  cache.set(id, user);
  return user;
}
// @@review end

// @@review start: Forgets a user
// @@voice Dropping the entry is enough: the next load fetches a fresh one.
export function forgetUser(id: string) {
  cache.delete(id);
}
// @@review end
