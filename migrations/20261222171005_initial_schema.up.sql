create table tags (
    id uuid default uuidv7() not null primary key,
    label varchar(100) unique not null check (trim(label) != ''),
    color varchar(7) not null check (color ~ '^#([a-f0-9]{3}|[a-f0-9]{6})$')
);

create table countries (
    code varchar(2) not null primary key check (code ~ '^[A-Z]{2}$'),
    name varchar(100) not null check (trim(name) != ''),
    is_visited bool default false not null
);

create table country_tags (
    country_code varchar(2) references countries(code) on delete cascade on update cascade,
    tag_id uuid references tags(id) on delete cascade on update cascade,
    primary key(country_code, tag_id)
);
