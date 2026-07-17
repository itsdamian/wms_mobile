package com.wms.pda.printAgent

/**
 * RustAgent - JNI interface to Rust library
 * Native methods for interacting with Rust Print Agent
 */
object RustAgent {
    
    init {
        System.loadLibrary("rust_agent")
    }
    
    /**
     * Start the Rust HTTP server
     * @param port Port number to listen on (default: 3100)
     * @return 0 on success, -1 on failure
     */
    external fun startServer(port: Int): Int
}
