import random
from datetime import datetime, timedelta

services = ["auth-service", "payment-service", "catalog-service", "order-service", "user-service"]

error_messages = {
    "auth-service": ["Invalid password", "Token expired", "Access denied", "Session timeout"],
    "payment-service": ["Timeout", "Payment declined", "Invalid card", "Currency error"],
    "catalog-service": ["Product not found", "Database timeout", "Cache miss", "Invalid category"],
    "order-service": ["Order not found", "Invalid quantity", "Shipping error", "Stock unavailable"],
    "user-service": ["User not found", "Email already exists", "Invalid credentials", "Account locked"],
}

warning_messages = {
    "auth-service": ["Too many attempts", "Weak password", "Unusual login location"],
    "payment-service": ["Slow response", "Retry attempted", "High latency"],
    "catalog-service": ["Low stock", "Deprecated API call", "Missing image"],
    "order-service": ["Delayed shipping", "Partial fulfillment", "Address incomplete"],
    "user-service": ["Profile incomplete", "Unverified email", "Stale session"],
}

info_messages = {
    "auth-service": ["User login success", "User logout", "Password changed"],
    "payment-service": ["Payment processed", "Refund issued", "Invoice generated"],
    "catalog-service": ["Product viewed", "Category browsed", "Search performed"],
    "order-service": ["Order placed", "Order shipped", "Order delivered"],
    "user-service": ["Profile updated", "Preferences saved", "Notification sent"],
}

def random_key_value():
    keys = ["user_id", "order_id", "product_id", "request_id", "session_id"]
    return f"{random.choice(keys)}={random.randint(1, 999)}"

base_time = datetime(2026, 4, 19, 8, 0, 0)
lines = []

for i in range(300_000):
    timestamp = base_time + timedelta(minutes=i)
    ts_str = timestamp.strftime("%Y-%m-%d %H:%M:%S")

    roll = random.random()
    if roll < 0.15:
        level = "ERROR"
        service = random.choice(services)
        msg = random.choice(error_messages[service])
    elif roll < 0.35:
        level = "WARNING"
        service = random.choice(services)
        msg = random.choice(warning_messages[service])
    else:
        level = "INFO"
        service = random.choice(services)
        msg = random.choice(info_messages[service])

    kv = random_key_value()
    lines.append(f"{ts_str} {level} {service} {msg} {kv}")

with open("diverse_log.txt", "w") as f:
    f.write("\n".join(lines) + "\n")

print(f"Generated {len(lines)} log entries to diverse_log.txt")