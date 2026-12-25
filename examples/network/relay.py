"""Bounded TCP rendezvous for Rust peer endpoints. No TLS termination."""
import argparse
import asyncio
from contextlib import suppress


class Relay:
    def __init__(self):
        self.waiting = {}
        self.connections = 0

    async def forward(self, reader, writer):
        while True:
            chunk = await asyncio.wait_for(reader.read(65536), 60)
            if not chunk:
                if writer.can_write_eof():
                    writer.write_eof()
                return
            writer.write(chunk)
            await asyncio.wait_for(writer.drain(), 15)

    async def accept(self, reader, writer):
        if self.connections >= 256:
            writer.close()
            return
        self.connections += 1
        token = None
        mine = None
        try:
            hello = await asyncio.wait_for(reader.readexactly(33), 5)
            token, side = hello[:32], hello[32]
            if side > 1:
                return
            if token not in self.waiting:
                mine = asyncio.get_running_loop().create_future()
                self.waiting[token] = (side, reader, writer, mine)
                finished = await asyncio.wait_for(mine, 45)
                await finished
            else:
                other, source, destination, notify = self.waiting[token]
                if side == other or notify.done():
                    return
                del self.waiting[token]
                finished = asyncio.get_running_loop().create_future()
                notify.set_result(finished)
                try:
                    await asyncio.wait_for(asyncio.gather(self.forward(reader, destination),
                                                          self.forward(source, writer)), 600)
                finally:
                    if not finished.done():
                        finished.set_result(None)
        except (asyncio.IncompleteReadError, asyncio.TimeoutError, OSError):
            pass
        finally:
            if token in self.waiting and self.waiting[token][3] is mine:
                del self.waiting[token]
            self.connections -= 1
            writer.close()
            with suppress(OSError, asyncio.TimeoutError):
                await asyncio.wait_for(writer.wait_closed(), 2)


async def main(host, port):
    server = await asyncio.start_server(Relay().accept, host, port)
    async with server:
        print(server.sockets[0].getsockname()[1], flush=True)
        await server.serve_forever()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--host", default="127.0.0.1")
    parser.add_argument("--port", default=8370, type=int)
    args = parser.parse_args()
    try:
        asyncio.run(main(args.host, args.port))
    except KeyboardInterrupt:
        pass
