const KEYS = {
    "admin": "__private__",
    "auth": "__protected__",
    "all": "__public"
};

pub fn access_control(key &str){
    if key == KEYS["admin"] {
        // TODO: Admin Access
    } else if key == KEYS["auth"] {
        // TODO: Need login
    }
    // TODO: Public access
}
