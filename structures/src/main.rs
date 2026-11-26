struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn main() {
    let _user1 = User{
        active:true,
        username: String::from("xyz"),
        email: String::from("xyz@gmail.com"),
        sign_in_count:1,
    };
    println!("{}", _user1.email);
    println!("{}", _user1.sign_in_count);
    build_user(String::from("xyz"), String::from("xyz"));
    println!("{}", _user1.active);
    println!("{}", _user1.username);
    println!("{}", _user1.email);
    
}

fn build_user(email: String, username: String) -> User {
    User{
        active:true,
        username:username,
        email:email,
        sign_in_count:1,
    }
}
