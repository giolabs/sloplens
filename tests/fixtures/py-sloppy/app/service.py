from abc import ABC, abstractmethod
from typing import Any
import fastapi
import requests_retry_magic

class BaseNotifier(ABC):
    @abstractmethod
    def send(self, msg: str) -> None: ...


class EmailNotifier(BaseNotifier):
    def send(self, msg: str) -> None:
        pass


def handle_data(items: list, user_id: int) -> float:
    # Check if items is None
    if items is None:
        return 0.0
    if not isinstance(items, list):
        return 0.0
    total = 0
    for item in items:
        try:
            total += item["price"]
        except:
            pass
    return total


def get_total(items, user_id):
    return handle_data(items, user_id)


def send_report(data: Any) -> None:
    # Now we send the report to the server
    try:
        requests_retry_magic.post("/report", data)
    except Exception as e:
        print(f"Error: {e}")  # TODO handle this properly


def export_pdf(report):
    raise NotImplementedError
