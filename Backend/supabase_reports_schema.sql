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
    payload JSONB
);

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
GRANT INSERT, SELECT ON public.reports TO anon, authenticated;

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
