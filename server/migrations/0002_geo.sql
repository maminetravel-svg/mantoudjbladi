CREATE TABLE wilayas (
    code     smallint PRIMARY KEY,
    name_ar  text NOT NULL,
    name_fr  text NOT NULL,
    centroid geography(Point, 4326)
);

CREATE TABLE communes (
    id          integer PRIMARY KEY,
    wilaya_code smallint NOT NULL REFERENCES wilayas (code),
    name_ar     text NOT NULL,
    name_fr     text NOT NULL,
    centroid    geography(Point, 4326)
);
CREATE INDEX communes_wilaya_idx ON communes (wilaya_code);
CREATE INDEX communes_centroid_idx ON communes USING gist (centroid);
