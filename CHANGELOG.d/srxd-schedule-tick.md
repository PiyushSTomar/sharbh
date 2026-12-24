section: Fixed
* The `srxd` schedule ticker no longer blocks the daemon. It now runs due schedules on a background thread, one tick at a time and in order with the other stateful requests. `srxd` continues to accept connections and relay frames while a tick waits on a locked database.
