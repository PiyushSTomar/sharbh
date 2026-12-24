section: Fixed
* A client that stops reading its `srxd` socket no longer stalls `srx-llm serve` replies for other clients. `srxd` gives back the shared `srx-llm` connection slot before it waits for room in a caller channel. A wait lasts at most 5 seconds, and at most 256 replies can wait for one caller. After a failed wait, `srxd` drops the stream of that caller and sends `CMD_LLM_CANCEL` to `srx-llm serve`.
* A slow client no longer loses inference stream chunks when its out channel is full.
