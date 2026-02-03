enum UserRole {
    Admin(String),
    User,
}

struct User {
    username: String,
    middle_name: Option<String>,
    email: String,
    role: UserRole,
    sign_in_count: u64,
    active: bool,
}

struct Database {
    users: Vec<User>,
}

impl User {
    fn new(username: String, middle_name: Option<String>, email: String, role: UserRole) -> Self {
        Self {
            username: username,
            middle_name: middle_name,
            email: email,
            role: role,
            sign_in_count: 0,
            active: true,
        }
    }

    fn deactivate(&mut self) {
        self.active = false;
    }

    fn increment_sign_in_count(&mut self) {
        self.sign_in_count += 1;
    }

    fn print_info(&self) {
        println!("User [{}] is active:[{}]", self.username, self.active);
    }

    fn can_delete_database(&self) -> bool {
        match &self.role {
            UserRole::Admin(code) if code == "12345" => {
                println!("Access Granted: {}", self.username);
                return true;
            }
            UserRole::User => {
                return false;
            }
            UserRole::Admin(_) => {
                println!("Access Denied: Wrong Admin Code");
                false
            }
        }
    }

    fn print_info_full(&self) {
        match &self.middle_name {
            Some(m_name) => {
                println!(
                    "User [{}], middle name: [{}] with email: [{}] is active:[{}] have signed:[{}] times",
                    self.username, m_name, self.email, self.active, self.sign_in_count
                );
            }
            None => {
                println!(
                    "User [{}] no middle name, with email: [{}] is active:[{}] have signed:[{}] times",
                    self.username, self.email, self.active, self.sign_in_count
                );
            }
        }
    }
}

impl Database {
    fn new() -> Self {
        Self { users: Vec::new() }
    }

    fn add_user(&mut self, u: User) {
        self.users.push(u);
    }

    fn find_user(&self, username: String) -> Option<&User> {
        for u in &self.users {
            if u.username == username {
                return Some(&u);
            }
        }
        None
    }
}
fn main() {
    let mut u = User::new(
        String::from("fake"),
        None,
        String::from("fake@email.com"),
        UserRole::User,
    );

    u.print_info();

    u.increment_sign_in_count();

    u.deactivate();

    u.print_info();

    u.can_delete_database();

    u.print_info_full();

    let admin_u = User::new(
        String::from("admin"),
        Some(String::from("lozic")),
        String::from("fake2@email.com"),
        UserRole::Admin(String::from("jj334g")),
    );

    admin_u.can_delete_database();

    match login(&u.username, String::from("1234")) {
        Ok(token) => {
            println!("Success: [{}]", token);
        }
        Err(err) => {
            println!("Login Filed: [{}]", err);
        }
    }
    match login(&admin_u.username, String::from("1234")) {
        Ok(token) => {
            println!("Success: [{}]", token);
        }
        Err(err) => {
            println!("Login Filed: [{}]", err);
        }
    }

    match login(&admin_u.username, String::from("12345")) {
        Ok(token) => {
            println!("Success: [{}]", token);
        }
        Err(err) => {
            println!("Login Filed: [{}]", err);
        }
    }

    let mut d = Database::new();

    d.add_user(u);
    d.add_user(admin_u);

    match d.find_user(String::from("admin")) {
        Some(u) => {
            println!("email: {}", u.email);
        }
        None => {
            println!("user don't exist");
        }
    }
}

fn login(username: &String, password: String) -> Result<String, String> {
    if username == "admin" && password == "12345" {
        Ok(String::from("ACCESS_TOKEN_XYZ"))
    } else if username == "admin" && password != "12345" {
        Err(String::from("Wrong password"))
    } else {
        Err(String::from("User not found"))
    }
}
