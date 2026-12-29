from decimal import Decimal


def class_mean(scores):
    if not scores:
        raise ValueError("empty")
    return (Decimal(sum(scores)) / len(scores)).quantize(Decimal("0.000001"))


def repeat_text(message):
    return message
