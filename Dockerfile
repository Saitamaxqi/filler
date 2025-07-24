# Use the official Rust image as a parent image
FROM rust:1.70

# Set the working directory in the container
WORKDIR /filler

# Copy the current directory contents into the container at /filler
COPY . .

# Build the application
RUN cargo build --release

# Make the binary executable
RUN chmod +x target/release/filler-bot

# Create a symlink for easier access
RUN ln -s /filler/target/release/filler-bot /filler/filler-bot

# Set the default command to run the application
CMD ["./target/release/filler-bot"]
