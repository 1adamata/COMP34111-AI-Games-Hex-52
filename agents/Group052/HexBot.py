import os
import subprocess
import sys

from src.AgentBase import AgentBase
from src.Board import Board
from src.Colour import Colour
from src.Move import Move

# время на ход в мс (на всю партию 5 минут)
MOVE_TIME_MS = 1000

_HERE = os.path.dirname(os.path.abspath(__file__))
# на Windows для локальных тестов движок называется hexengine-rs.exe
_EXE = ".exe" if os.name == "nt" else ""
ENGINE_PATH = os.path.join(_HERE, "hexengine-rs" + _EXE)
# стратегии, которые выиграли в наших турнирах
ENGINE_ARGS = ["-threats", "-deadcells", "-bridges", "-edge", "-rave", "-mustplay"]


class HexBotRust(AgentBase):
    def __init__(self, colour: Colour):
        super().__init__(colour)
        self.engine = None
        self._start_engine()

    def _start_engine(self):
        try:
            # после git с Windows у файла может не быть права на запуск
            if os.name != "nt" and not os.access(ENGINE_PATH, os.X_OK):
                os.chmod(ENGINE_PATH, 0o755)
            self.engine = subprocess.Popen(
                [ENGINE_PATH, str(MOVE_TIME_MS), *ENGINE_ARGS],
                stdin=subprocess.PIPE,
                stdout=subprocess.PIPE,
                stderr=None,
                text=True,
                bufsize=1,
            )
        except OSError as e:
            print(f"Group052: cannot start engine: {e}", file=sys.stderr)
            self.engine = None

    def _ask_engine(self, message: str, turn: int, board: Board) -> Move | None:
        if self.engine is None or self.engine.poll() is not None:
            return None
        try:
            self.engine.stdin.write(message + "\n")
            self.engine.stdin.flush()
            x, y = map(int, self.engine.stdout.readline().strip().split(","))
        except (OSError, ValueError) as e:
            print(f"Group052: bad engine answer ({e})", file=sys.stderr)
            return None
        # -1,-1 = свап, разрешён только на 2-м ходу
        if (x, y) == (-1, -1):
            return Move(x, y) if turn == 2 else None
        if 0 <= x < board.size and 0 <= y < board.size and board.tiles[x][y].colour is None:
            return Move(x, y)
        print(f"Group052: engine sent illegal move {x},{y}", file=sys.stderr)
        return None

    @staticmethod
    def _safe_move(board: Board) -> Move:
        # запасной ход
        c = board.size // 2
        empty = [(x, y) for x in range(board.size) for y in range(board.size)
                 if board.tiles[x][y].colour is None]
        x, y = min(empty, key=lambda t: abs(t[0] - c) + abs(t[1] - c) + abs(t[0] + t[1] - 2 * c))
        return Move(x, y)

    def make_move(self, turn: int, board: Board, opp_move: Move | None) -> Move:
        board_string = board.to_protocol_string()
        if opp_move is None:
            message = f"START;;{board_string};{turn};"
        elif opp_move.x == -1 and opp_move.y == -1:
            message = f"SWAP;;{board_string};{turn};"
        else:
            message = f"CHANGE;{opp_move.x},{opp_move.y};{board_string};{turn};"

        move = self._ask_engine(message, turn, board)
        if move is None:
            # страховка перезапускаем
            if self.engine is not None:
                self.engine.kill()
            self._start_engine()
            move = self._ask_engine(message, turn, board)
        return move if move is not None else self._safe_move(board)
