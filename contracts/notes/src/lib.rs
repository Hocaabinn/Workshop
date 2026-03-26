#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec};

// Struktur data untuk Buku
#[contracttype]
#[derive(Clone, Debug)]
pub struct Book {
    pub id: u64,           // ID unik buku
    pub title: String,     // Judul buku
    pub author: String,    // Penulis
    pub year: u32,         // Tahun terbit
}

// Storage key untuk data buku
const BOOK_DATA: Symbol = symbol_short!("BK_DATA");

#[contract]
pub struct BookInventoryContract;

#[contractimpl]
impl BookInventoryContract {
    
    // 1. Fungsi untuk melihat semua koleksi buku
    pub fn get_all_books(env: Env) -> Vec<Book> {
        env.storage().instance().get(&BOOK_DATA).unwrap_or(Vec::new(&env))
    }

    // 2. Fungsi untuk menambah buku baru ke koleksi
    pub fn add_book(env: Env, title: String, author: String, year: u32) -> String {
        let mut books: Vec<Book> = env.storage().instance().get(&BOOK_DATA).unwrap_or(Vec::new(&env));
        
        // Buat objek buku baru
        let new_book = Book {
            id: env.prng().gen::<u64>(), // Generate ID otomatis
            title,
            author,
            year,
        };
        
        books.push_back(new_book);
        
        // Simpan kembali ke storage
        env.storage().instance().set(&BOOK_DATA, &books);
        
        String::from_str(&env, "Buku berhasil didaftarkan ke koleksi!")
    }

    // 3. Fungsi untuk menghapus buku berdasarkan ID
    pub fn remove_book(env: Env, id: u64) -> String {
        let mut books: Vec<Book> = env.storage().instance().get(&BOOK_DATA).unwrap_or(Vec::new(&env));
        
        for i in 0..books.len() {
            if books.get(i).unwrap().id == id {
                books.remove(i);
                env.storage().instance().set(&BOOK_DATA, &books);
                return String::from_str(&env, "Buku telah dihapus.");
            }
        }
        
        String::from_str(&env, "Buku tidak ditemukan.")
    }
}

mod test;