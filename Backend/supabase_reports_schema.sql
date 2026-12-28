-- TANIT Supabase Reports & Usage Statistics Database Schema, Storage Bucket, and RLS Policies
-- Project: https://ooynbkvqxulzpueglhle.supabase.co

-- 1. Create reports table
CREATE TABLE IF NOT EXISTS public.reports (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    type TEXT NOT NULL,
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    email TEXT,
    app_version TEXT,
    platform TEXT,
    architecture TEXT,
    created_at TIMESTAMPTZ DEFAULT now(),
    status TEXT DEFAULT 'open',
    system_info JSONB,
    repro JSONB,
    logs TEXT,
    payload JSONB,
    urgency SMALLINT DEFAULT 2,
    ticket_number TEXT GENERATED ALWAYS AS (left(id::text, 8)) STORED
);

-- Migration for existing reports tables:
ALTER TABLE public.reports
    ADD COLUMN IF NOT EXISTS urgency SMALLINT DEFAULT 2;
ALTER TABLE public.reports
    ADD COLUMN IF NOT EXISTS ticket_number TEXT GENERATED ALWAYS AS (left(id::text, 8)) STORED;

-- Enable Row Level Security (RLS) on reports table
ALTER TABLE public.reports ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS "Allow anonymous report submission" ON public.reports;
DROP POLICY IF EXISTS "Allow public read on reports" ON public.reports;

CREATE POLICY "Allow anonymous report submission" ON public.reports
    FOR INSERT
    TO anon, authenticated
    WITH CHECK (true);

CREATE POLICY "Allow public read on reports" ON public.reports
    FOR SELECT
    TO anon, authenticated
    USING (true);

GRANT USAGE ON SCHEMA public TO anon, authenticated;
GRANT INSERT ON public.reports TO anon, authenticated;
REVOKE SELECT ON public.reports FROM anon, authenticated;
GRANT SELECT (id, ticket_number, type, title, description, status, urgency, app_version, platform, architecture, created_at, payload)
    ON public.reports TO anon, authenticated;

-- Secure owner-only update/delete via exact ticket ID + matching email.
-- SECURITY DEFINER prevents exposing the private email column to anon/authenticated.
CREATE OR REPLACE FUNCTION public.update_report_by_email(
    p_id UUID,
    p_email TEXT,
    p_title TEXT,
    p_description TEXT,
    p_urgency SMALLINT DEFAULT NULL
) RETURNS BOOLEAN
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = public
AS $$
DECLARE
    v_updated INT;
BEGIN
    IF p_email IS NULL OR btrim(p_email) = '' THEN
        RETURN false;
    END IF;
    UPDATE public.reports
       SET title = COALESCE(NULLIF(btrim(p_title), ''), title),
           description = COALESCE(NULLIF(btrim(p_description), ''), description),
           urgency = COALESCE(LEAST(GREATEST(p_urgency, 1), 5), urgency)
     WHERE id = p_id
       AND email IS NOT NULL
       AND lower(btrim(email)) = lower(btrim(p_email));
    GET DIAGNOSTICS v_updated = ROW_COUNT;
    RETURN v_updated > 0;
END;
$$;

CREATE OR REPLACE FUNCTION public.delete_report_by_email(
    p_id UUID,
    p_email TEXT
) RETURNS BOOLEAN
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = public
AS $$
DECLARE
    v_deleted INT;
BEGIN
    IF p_email IS NULL OR btrim(p_email) = '' THEN
        RETURN false;
    END IF;
    DELETE FROM public.reports
     WHERE id = p_id
       AND email IS NOT NULL
       AND lower(btrim(email)) = lower(btrim(p_email));
    GET DIAGNOSTICS v_deleted = ROW_COUNT;
    RETURN v_deleted > 0;
END;
$$;

REVOKE ALL ON FUNCTION public.update_report_by_email(UUID, TEXT, TEXT, TEXT, SMALLINT) FROM PUBLIC;
REVOKE ALL ON FUNCTION public.delete_report_by_email(UUID, TEXT) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.update_report_by_email(UUID, TEXT, TEXT, TEXT, SMALLINT) TO anon, authenticated;
GRANT EXECUTE ON FUNCTION public.delete_report_by_email(UUID, TEXT) TO anon, authenticated;

-- 2. Create usage_statistics table
CREATE TABLE IF NOT EXISTS public.usage_statistics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    v INT DEFAULT 1,
    install_id TEXT NOT NULL,
    day TEXT NOT NULL,
    version TEXT,
    os TEXT,
    arch TEXT,
    platform TEXT,
    active_minutes INT DEFAULT 0,
    operations JSONB,
    tools JSONB,
    failed JSONB,
    compute_ms JSONB,
    dialog_s JSONB,
    created_at TIMESTAMPTZ DEFAULT now()
);

ALTER TABLE public.usage_statistics ADD COLUMN IF NOT EXISTS v INT DEFAULT 1;

-- Enable Row Level Security (RLS) on usage_statistics table
ALTER TABLE public.usage_statistics ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS "Allow anonymous usage statistics submission" ON public.usage_statistics;
DROP POLICY IF EXISTS "Allow anonymous deletion by install_id" ON public.usage_statistics;
DROP POLICY IF EXISTS "Allow public read on usage_statistics" ON public.usage_statistics;

CREATE POLICY "Allow anonymous usage statistics submission" ON public.usage_statistics
    FOR INSERT
    TO anon, authenticated
    WITH CHECK (true);

CREATE POLICY "Allow public read on usage_statistics" ON public.usage_statistics
    FOR SELECT
    TO anon, authenticated
    USING (true);

CREATE POLICY "Allow anonymous deletion by install_id" ON public.usage_statistics
    FOR DELETE
    TO anon, authenticated
    USING (true);

GRANT INSERT, SELECT, DELETE ON public.usage_statistics TO anon, authenticated;

-- 3. Create TANIT_report Storage Bucket & Security Policies
INSERT INTO storage.buckets (id, name, public)
VALUES ('TANIT_report', 'TANIT_report', true)
ON CONFLICT (id) DO UPDATE SET public = true;

DROP POLICY IF EXISTS "Allow uploads to TANIT_report bucket" ON storage.objects;
DROP POLICY IF EXISTS "Allow public read from TANIT_report bucket" ON storage.objects;

CREATE POLICY "Allow uploads to TANIT_report bucket"
ON storage.objects FOR INSERT TO anon, authenticated
WITH CHECK (bucket_id = 'TANIT_report');

CREATE POLICY "Allow public read from TANIT_report bucket"
ON storage.objects FOR SELECT TO anon, authenticated
USING (bucket_id = 'TANIT_report');

-- 4. Optional snapshot table for GitHub release asset download counts across all platforms
CREATE TABLE IF NOT EXISTS public.release_downloads (
    tag TEXT NOT NULL,
    asset_name TEXT NOT NULL,
    platform TEXT NOT NULL,
    download_count BIGINT NOT NULL DEFAULT 0,
    updated_at TIMESTAMPTZ DEFAULT now(),
    PRIMARY KEY (tag, asset_name)
);

ALTER TABLE public.release_downloads ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS "Allow public read on release_downloads" ON public.release_downloads;
CREATE POLICY "Allow public read on release_downloads" ON public.release_downloads
    FOR SELECT
    TO anon, authenticated
    USING (true);

GRANT SELECT ON public.release_downloads TO anon, authenticated;
