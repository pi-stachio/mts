A Compression library written in Rust.

mts - Make Things Smaller

huffman works standalone on any byte stream. 

lz77 also works standalone. It produces Tokens, but there is no code yet to serialize those tokens to/from bytes on disk. Right now they only exist as an in-memory Vec<Token>

lz77 and Huffman dont yet have one pipeline, which is what would make them competitive on compression ratio.

ToDo:
Make it able to run on a file from terminal.
