CREATE TABLE scans (
    id     uuid PRIMARY KEY,
    path   text NOT NULL,
    task   text NOT NULL,
    report text NOT NULL
);
