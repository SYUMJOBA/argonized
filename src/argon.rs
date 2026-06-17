use std::sync::OnceLock;

use argon2::{Argon2, PasswordHasher, password_hash::{SaltString, rand_core::OsRng}};

static ARGON_OBJECT: OnceLock<Argon2> = OnceLock::new();
fn get_argon_object() -> &'static Argon2<'static> {
	ARGON_OBJECT.get_or_init(||
		Argon2::new(
			argon2::Algorithm::Argon2id,
			argon2::Version::V0x13,
			argon2::Params::new(
				dotenv::var("ARGON2_m_cost").expect("could not fetch argon 2 m cost from dotenv").parse().expect("could not parse argon 2 m cost"),
				dotenv::var("ARGON2_t_cost").expect("could not fetch argon 2 t cost from dotenv").parse().expect("could not parse argon 2 t cost"),
				dotenv::var("ARGON2_p_cost").expect("could not fetch argon 2 p cost from dotenv").parse().expect("could not parse argon 2 p cost"),
				Some(dotenv::var("ARGON2_outputlen").expect("could not fetch argon 2 output len").parse().expect("could not parse argon 2 output len"))
			).expect("could not create params object")
		)
	)
}

pub struct ArgonService;

impl ArgonService {
	pub fn encrypt<T>(compressing: T) -> String where T: Into<String> {
		let password: String = compressing.into();

		let salt = SaltString::generate(&mut OsRng);

		let object = get_argon_object().hash_password(password.as_bytes(), &salt).expect("could not hash password correctly");

		object.to_string()
	}
}
