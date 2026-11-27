CREATE TABLE IF NOT EXISTS reservations (
    id VARCHAR(64) PRIMARY KEY,
    customer_id VARCHAR(64) NOT NULL DEFAULT '',
    guest_name VARCHAR(255) NOT NULL DEFAULT '',
    guest_contact VARCHAR(255) NOT NULL DEFAULT '',
    room_number VARCHAR(32) NOT NULL DEFAULT '',
    room_type VARCHAR(64) NOT NULL DEFAULT '',
    check_in DATE NULL,
    check_out DATE NULL,
    num_guests INT NOT NULL DEFAULT 1,
    channel VARCHAR(32) NOT NULL DEFAULT '',
    status VARCHAR(32) NOT NULL DEFAULT '',
    created_at TIMESTAMP NULL
);
