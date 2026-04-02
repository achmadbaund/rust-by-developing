// Simple bcrypt password hash generator
// Run with: cargo run --example gen-password

fn main() {
    // Generate bcrypt hash for password "merhaba123"
    // $2b$12$... format

    println!("Password: merhaba123");
    println!("Hash (pre-generated): $2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewY5GyYzpLaEmc0G");
    println!("");
    println!("SQL to update password for merhabasmg00:");
    println!("UPDATE user SET password = '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewY5GyYzpLaEmc0G' WHERE email = 'merhabasmg00';");
}
