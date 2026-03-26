# Stellar Book Inventory DApp

**Stellar Book Inventory DApp** - Blockchain-Based Decentralized Book Management System

## Project Description

Stellar Book Inventory DApp is a decentralized smart contract solution built on the Stellar blockchain using Soroban SDK. It provides a secure, immutable platform for managing a collection of books directly on the blockchain. The contract ensures that your library data is stored transparently and is only manageable through predefined smart contract functions, eliminating reliance on centralized database providers.

The system allows users to add new books, view the entire collection, and remove books, leveraging the efficiency and security of the Stellar network. Each book is uniquely identified and stored within the contract's instance storage alongside its title, author, and publication year, ensuring data persistence and reliability.

## Project Vision

Our vision is to revolutionize library and book management in the digital age by:

- **Decentralizing Data**: Moving inventory management from centralized servers to a global, distributed blockchain
- **Ensuring Ownership**: Empowering organizations and individuals to have complete control over their digital collections
- **Guaranteeing Immutability**: Providing a permanent, tamper-proof record of books that cannot be maliciously altered
- **Building Trustless Systems**: Creating a platform where data integrity is guaranteed by code, not by company promises

## Key Features

### 1. **Simple Book Registration**

- Add books to the inventory with just one function call
- Specify title, author, and publication year for each book
- Automated ID generation for unique identification
- Persistent storage on the Stellar blockchain

### 2. **Efficient Data Retrieval**

- Fetch all stored books in a single call
- Structured data representation for easy frontend integration
- Quick access to your entire book collection

### 3. **Secure Deletion**

- Remove specific books using their unique IDs
- Permanent removal from the contract storage
- Clean and efficient inventory management

### 4. **Stellar Network Integration**

- Leverages the high speed and low cost of Stellar
- Built using the modern Soroban Smart Contract SDK

## Contract Details

- Contract Address (Testnet): `CCDNI6E5RGDFJSZ24JOVLSUE6XRZ4RDEJKP6OPSWYVQNF7W7WLI5I6WF`
  ![Book Inventory DApp](picture.png)

## Future Scope

1. **Category Management**: Add genres and ISBN tags to organize books efficiently
2. **Library Lending System**: Extend support to track which user borrows which book
3. **Decentralized UI Hosting**: Host the frontend on IPFS or similar decentralized platforms

---

## Technical Requirements

- Soroban SDK
- Rust programming language
- Stellar blockchain network

## Getting Started

Deploy the smart contract to Stellar's Soroban testnet and interact with it using the three main functions:

- `add_book(title, author, year)` - Add a new book to the collection
- `get_all_books()` - Retrieve all stored books from the contract
- `remove_book(id)` - Remove a specific book by its ID

---

**Stellar Book Inventory DApp** - Securing Your Collections on the Blockchain
