---
name: recording-manual-passages
description: Records bus passages the user watched at a stop ("o 631 passou às 10h36", "não passou") as manual rows in `passages`. Use when the user reports when a bus went by, or did not, at a registered stop.
---

# Recording manual passages

The user notes buses at their stops and later sends a batch: line, stop, day, and the local time each bus went by, or that it never came. Each note becomes one `passages` row with `origin = 'manual'`, matched to the source trip it was. There is no page for this; write to the database with `psql`.

Every SQL below runs through:

```sh
set -a; . ./.env; set +a; psql "$DATABASE_URL" -c "..."
```

## Facts the SQL relies on

- Timestamps are stored in UTC, without time zone. Convert local times in SQL, never by hand: `timestamp '2026-12-09 10:36' at time zone 'America/Sao_Paulo' at time zone 'UTC'` gives the UTC value to store.
- `passages` is unique on `(stop_id, network, trip_feed_id, operating_on, origin)`: a manual row sits beside the GPS row of the same trip, never replaces it.
- `status` is `passed` (with `passed_at`) or `not_passed` (`passed_at` null). `route_short_name` is the line number as the source writes it (`631`, `0355`).
- `operating_on` is the service day. A bus after midnight on a trip that started the evening before belongs to the previous day.
- `trip_feed_id` ends in `P<HHMMSS>`, the trip's departure from its first stop, not the time at the user's stop.

## Steps

1. **Read the batch into entries.** One entry per bus: stop, line, absolute date (resolve "ontem", "segunda" against today's date), local time, passed or not. Done when every note maps to one entry. When a stop or line is ambiguous, ask once for the whole batch.

2. **Resolve each stop** to its `stops.id` by code or name:

   ```sql
   select id, code, name, destination, metropolitan_stop_id from stops order by id;
   ```

   A line on a metropolitan network is `network = 'metropolitan'`. It only exists at a stop with `metropolitan_stop_id` set.

3. **Match each entry to its trip** among that day's predictions, nearest scheduled time first:

   ```sql
   select trip_feed_id, network,
          max(scheduled_at) at time zone 'UTC' at time zone 'America/Sao_Paulo' as scheduled_local
   from predictions
   where stop_id = 4 and route_short_name = '631' and operating_on = '2026-12-09'
     and scheduled_at is not null
   group by trip_feed_id, network
   order by abs(extract(epoch from max(scheduled_at)
                - (timestamp '2026-12-09 10:36' at time zone 'America/Sao_Paulo' at time zone 'UTC')))
   limit 3;
   ```

   Take the first row. Ask the user before recording an entry when the nearest trip is more than 15 minutes off, or the second row is about as near as the first.

   **No predictions for that day** happens when the stop was registered later or collection was off. Fall back to the source's current board, `curl -s "https://mobilibus.com/api/departures?project_id=332&stop_id=<source_stop_id>"` (`625` and `metropolitan_stop_id` for the metropolitan network). Match on the `time` of the departure, and tell the user the trip came from today's timetable, assumed equal on that day.

4. **Record every matched entry** in one upsert, so a corrected note overwrites its earlier manual row:

   ```sql
   insert into passages (stop_id, network, trip_feed_id, route_short_name, operating_on,
                         scheduled_at, status, passed_at, origin, created_at, updated_at)
   values (4, 'sim', '3172895S700449P102900', '631', '2026-12-09',
           timestamp '2026-12-09 10:37:17' at time zone 'America/Sao_Paulo' at time zone 'UTC',
           'passed',
           timestamp '2026-12-09 10:36' at time zone 'America/Sao_Paulo' at time zone 'UTC',
           'manual', now() at time zone 'UTC', now() at time zone 'UTC')
   on conflict (stop_id, network, trip_feed_id, operating_on, origin) do update
   set scheduled_at = excluded.scheduled_at, status = excluded.status,
       passed_at = excluded.passed_at, updated_at = excluded.updated_at
   returning id, trip_feed_id, operating_on, status, passed_at;
   ```

   Done when `returning` lists one row per entry.

5. **Report** one table to the user, times as `10h37` without seconds: stop, line, day, scheduled at the stop, passed (local), difference in minutes (`+` late, `-` early), and the GPS row of the same trip when there is one:

   ```sql
   select trip_feed_id, status, passed_at at time zone 'UTC' at time zone 'America/Sao_Paulo' as passed_local
   from passages where stop_id = 4 and operating_on = '2026-12-09' and origin = 'gps';
   ```

   List the entries left unrecorded, and why, below the table.
