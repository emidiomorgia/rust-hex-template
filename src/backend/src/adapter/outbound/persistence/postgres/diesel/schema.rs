diesel::table! {
    product (id) {
        id -> Int8,
        sku -> Varchar,
        name -> Varchar,
        description -> Nullable<Varchar>,
        category -> Varchar,
        price -> Numeric,
        stock -> Int4,
        active -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    stock_item (sku) {
        sku -> Varchar,
        product_name -> Varchar,
        on_hand -> Int4,
        allocated -> Int4,
        version -> Int8,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    stock_reservation (id) {
        id -> Uuid,
        sku -> Varchar,
        customer_code -> Varchar,
        quantity -> Int4,
        note -> Nullable<Varchar>,
        version -> Int8,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::joinable!(stock_reservation -> stock_item (sku));
diesel::allow_tables_to_appear_in_same_query!(stock_item, stock_reservation);
