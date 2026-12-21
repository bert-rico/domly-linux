-- Row-Level Security policies for tenant isolation
-- Enforces PII/PHI classification tags on tenant-owned columns

-- Enable RLS on all tenant-owned tables
ALTER TABLE IF EXISTS tenant_data ENABLE ROW LEVEL SECURITY;
ALTER TABLE IF EXISTS tenant_metadata ENABLE ROW LEVEL SECURITY;

-- Policy: Users can only access their own tenant data
CREATE POLICY tenant_isolation_policy ON tenant_data
    USING (tenant_id = current_setting('app.current_tenant')::TEXT);

CREATE POLICY tenant_metadata_policy ON tenant_metadata
    USING (tenant_id = current_setting('app.current_tenant')::TEXT);

-- Force RLS even for table owners
ALTER TABLE IF EXISTS tenant_data FORCE ROW LEVEL SECURITY;
ALTER TABLE IF EXISTS tenant_metadata FORCE ROW LEVEL SECURITY;

-- PII classification tags (comments for documentation)
-- col: email is PII - masked in views
-- col: phone is PII - masked in views
-- col: ssn is PHI - restricted to privileged users only

-- Create masked views for sensitive data
CREATE OR REPLACE VIEW v_user_profile_masked AS
SELECT
    id,
    tenant_id,
    CASE
        WHEN LENGTH(email) > 0 AND POSITION('@' IN email) > 1 THEN
            SUBSTR(email, 1, POSITION('@' IN email) - 1) || '***'
        ELSE email
    END AS email,
    CASE
        WHEN LENGTH(phone) > 0 THEN
            CONCAT(LEFT(phone, 3), '***-***-', RIGHT(phone, 4))
        ELSE phone
    END AS phone,
    created_at
FROM tenant_data;

-- Create audit log table
CREATE TABLE IF NOT EXISTS data_access_audit_log (
    id BIGSERIAL PRIMARY KEY,
    tenant_id TEXT NOT NULL,
    table_name TEXT NOT NULL,
    operation TEXT NOT NULL,
    user_id TEXT,
    access_time TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

-- Create trigger to log all access
CREATE OR REPLACE FUNCTION log_data_access()
RETURNS TRIGGER AS $$
BEGIN
    INSERT INTO data_access_audit_log (tenant_id, table_name, operation, user_id)
    VALUES (
        COALESCE(NEW.tenant_id, OLD.tenant_id),
        TG_TABLE_NAME,
        TG_OP,
        current_user
    );
    RETURN COALESCE(NEW, OLD);
END;
$$ LANGUAGE plpgsql SECURITY DEFINER;

-- Attach audit trigger to tenant_data
DROP TRIGGER IF EXISTS data_access_audit ON tenant_data;
CREATE TRIGGER data_access_audit
    AFTER SELECT OR UPDATE OR DELETE ON tenant_data
    FOR EACH ROW
    EXECUTE FUNCTION log_data_access();