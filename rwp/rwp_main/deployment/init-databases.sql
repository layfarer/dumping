SELECT format ('CREATE ROLE todo_app LOGIN PASSWORD %L', :'app_pw')
WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'todo_app') \gexec
SELECT format('ALTER ROLE todo_app PASSWORD %L', :'app_pw') \gexec
GRANT todo_app TO CURRENT_USER;
ALTER DATABASE to_do OWNER TO todo_app;
SELECT 'CREATE DATABASE auth OWNER todo_app'
WHERE NOT EXISTS (SELECT FROM pg_database WHERE datname = 'auth') \gexec
