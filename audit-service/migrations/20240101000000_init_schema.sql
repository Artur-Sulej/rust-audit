-- Create the main table partitioned by time (Commercial Best Practice for Logs)
CREATE TABLE audit_events (
    id UUID NOT NULL,
    correlation_id UUID,
    actor_id TEXT NOT NULL,
    actor_type TEXT NOT NULL,
    action TEXT NOT NULL,
    resource_id TEXT NOT NULL,
    resource_type TEXT NOT NULL,
    metadata JSONB NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL,
    
    -- Partition key must be part of the primary key
    PRIMARY KEY (created_at, id)
) PARTITION BY RANGE (created_at);

-- Create default partition for "future" or overflow
CREATE TABLE audit_events_default PARTITION OF audit_events DEFAULT;

-- Create partition for the current month (Example: 2024-01)
-- In a real app, you'd have a cron job creating these.
CREATE TABLE audit_events_2024_01 PARTITION OF audit_events
    FOR VALUES FROM ('2024-01-01') TO ('2024-02-01');

CREATE TABLE audit_events_2024_02 PARTITION OF audit_events
    FOR VALUES FROM ('2024-02-01') TO ('2024-03-01');

-- Indexes for common query patterns (SaaS features)
CREATE INDEX idx_audit_events_actor ON audit_events (actor_id, created_at);
CREATE INDEX idx_audit_events_resource ON audit_events (resource_id, created_at);
CREATE INDEX idx_audit_events_metadata ON audit_events USING gin (metadata);
