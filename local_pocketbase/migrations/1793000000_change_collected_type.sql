-- SQL migration to change collected column type
-- Up: Change collected from timestamp without time zone to with time zone
-- Down: Revert back to timestamp without time zone

-- Up section
BEGIN;
    ALTER TABLE db_metrics ALTER COLUMN collected TYPE timestamp with time zone;
    -- Preserve existing data by converting it
    UPDATE db_metrics SET collected = collected;
    COMMIT;

-- Down section (revert)
BEGIN;
    ALTER TABLE db_metrics ALTER COLUMN collected TYPE timestamp without time zone;
    -- Data will be preserved but without timezone info
