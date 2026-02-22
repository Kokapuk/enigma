use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;

const INPUT_CHARSET: &str = "QWERTYUIOPASDFGHJKLZXCVBNMqwertyuiopasdfghjklzxcvbnm1234567890 ";
const ENCRYPTED_CHUNK_CHARSET: &str =
    "QWERTYUIOPASDFGHJKLZXCVBNMqwertyuiopasdfghjklzxcvbnm1234567890";
const ENCRYPTED_CHUNK_SIZE: usize = 3;
const MAGIC: u64 = 0x9E3779B9;

fn get_u64_seed_from_string(string: String) -> u64 {
    let mut hasher = DefaultHasher::new();
    string.hash(&mut hasher);
    hasher.finish()
}

fn get_random_generator(seed: u64) -> StdRng {
    StdRng::seed_from_u64(seed)
}

fn create_encrypted_chunk(character: char, seed: u64) -> String {
    let mut rng = get_random_generator(seed + (character as u64));
    let mut encrypted_chunk = String::new();

    for _ in 0..ENCRYPTED_CHUNK_SIZE {
        let encryption_char_index = rng.random_range(0..ENCRYPTED_CHUNK_CHARSET.len());
        let encryption_char = ENCRYPTED_CHUNK_CHARSET.as_bytes()[encryption_char_index] as char;

        encrypted_chunk.push(encryption_char);
    }

    encrypted_chunk
}

fn create_encryption_character_map(seed: u64) -> HashMap<char, String> {
    let mut map = HashMap::<char, String>::new();

    for character in INPUT_CHARSET.chars() {
        let encrypted_chunk = create_encrypted_chunk(character, seed);
        map.insert(character, encrypted_chunk);
    }

    map
}

fn create_offset_seed(base_seed: u64, offset: u64) -> u64 {
    (base_seed ^ offset).wrapping_mul(MAGIC)
}

fn encrypt(text: String, string_seed: String) -> String {
    let base_seed = get_u64_seed_from_string(string_seed);
    let mut encrypted = String::new();
    let mut skip_index_correction = 0;

    for (index, character) in text.char_indices() {
        if !INPUT_CHARSET.contains(character) {
            skip_index_correction += 1;
            continue;
        }

        let seed = create_offset_seed(base_seed, (index - skip_index_correction) as u64);
        let character_map = create_encryption_character_map(seed);

        encrypted += character_map.get(&character).unwrap();
    }

    encrypted
}

fn extract_encrypted_chunks(text: String) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();

    chars
        .chunks(ENCRYPTED_CHUNK_SIZE)
        .map(|chunk| chunk.iter().collect::<String>())
        .collect()
}

fn decrypt(text: String, string_seed: String) -> String {
    let base_seed = get_u64_seed_from_string(string_seed);
    let mut decrypted = String::new();
    let encrypted_chunks = extract_encrypted_chunks(text);

    for (index, chunk) in encrypted_chunks.iter().enumerate() {
        let seed = create_offset_seed(base_seed, index as u64);
        let character_map = create_encryption_character_map(seed);

        let decrypted_char = character_map
            .iter()
            .find_map(|(key, val)| if *val == *chunk { Some(key) } else { None })
            .unwrap();

        decrypted.push(*decrypted_char);
    }

    decrypted
}

fn main() {
    println!("c/d:");
    let mut action = String::new();
    io::stdin().read_line(&mut action).unwrap();
    action = action.trim().to_string();

    println!("Text:");
    let mut text = String::new();
    io::stdin().read_line(&mut text).unwrap();
    text = text.trim().to_string();

    println!("Seed:");
    let mut string_seed = String::new();
    io::stdin().read_line(&mut string_seed).unwrap();
    string_seed = string_seed.trim().to_string();

    if action == "c" {
        println!("{}", encrypt(text, string_seed));
    } else if action == "d" {
        println!("{}", decrypt(text, string_seed));
    }
}
