"""Live local PTY movement, firing, pulse, quit and independent score."""
import os
from pathlib import Path
import sqlite3
import tempfile
from test_live_keypress import run_case, ROOT
BIN=ROOT/"target/release/fail2play"

def main():
    with tempfile.TemporaryDirectory() as tmp:
        db=Path(tmp)/"score.sqlite3"
        with sqlite3.connect(db) as conn:
            conn.executescript((ROOT/"schema.sql").read_text())
        env=dict(os.environ,SSH_CONNECTION="127.0.0.1 12345 127.0.0.1 2222",TARPIT_SCORE_DB=str(db))
        run_case("port-invaders",[str(BIN),"--game","port-invaders"],env)
        with sqlite3.connect(db) as conn:
            rows=conn.execute("SELECT game_id,source_ip,depth,outcome FROM game_high_score").fetchall()
            assert rows==[("port-invaders","127.0.0.1",0,"quit")],rows
            assert conn.execute("SELECT COUNT(*) FROM high_score").fetchone()==(0,)
        print("PASS: Port Invaders independent score persistence")
if __name__=="__main__":main()
