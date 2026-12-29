-- Read by the Supabase CLI before the migrations, in its throwaway databases only (GitHub's
-- tests); the real project never runs it. The CLI's image gives visitors and members rights on
-- every new table and function; the real project doesn't. Without this, the tests would run
-- with looser rights than the real database, and tools/db-update.py would find it different.
alter default privileges for role postgres in schema public revoke select, insert, update, delete on tables from anon, authenticated, service_role;
alter default privileges for role postgres in schema public revoke all on sequences from anon, authenticated, service_role;
alter default privileges for role postgres in schema public revoke execute on functions from anon, authenticated, service_role;
