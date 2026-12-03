"""Exercise Flask-WTF's form behavior without printing generated CSRF tokens."""

import json
import sys

from flask import Flask
from flask_wtf import FlaskForm
from flask_wtf.csrf import generate_csrf, validate_csrf
from wtforms import IntegerField, SelectField, StringField
from wtforms.validators import DataRequired, Length, NumberRange, ValidationError


class RegistrationForm(FlaskForm):
    name = StringField("Name", validators=[DataRequired(), Length(min=3, max=20)])
    age = IntegerField("Age", validators=[NumberRange(min=18, max=100)])
    role = SelectField("Role", choices=[("reader", "Reader"), ("writer", "Writer")])


def form_case(app, case):
    inputs = {
        "valid": {"name": "Ada", "age": "37", "role": "writer"},
        "invalid": {"name": "A", "age": "12", "role": "admin"},
        "malformed": {"name": "", "age": "no-number", "role": "reader"},
    }
    with app.test_request_context("/register", method="POST", data=inputs[case]):
        form = RegistrationForm(meta={"csrf": False})
        return {
            "valid": form.validate_on_submit(),
            "data": form.data,
            "errors": form.errors,
            "rendered_name": str(form.name()),
            "rendered_role": str(form.role()),
        }


def csrf_case(app):
    with app.test_request_context("/register", method="POST"):
        token = generate_csrf()
        validate_csrf(token)
        errors = {}
        for label, candidate in [("missing", None), ("invalid", "invalid-csrf-fixture")]:
            try:
                validate_csrf(candidate)
            except ValidationError as error:
                errors[label] = str(error)
        return {"generated_token_validates": True, "errors": errors}


app = Flask(__name__)
app.secret_key = "public-field-test-fixture"
case = sys.argv[1]
result = csrf_case(app) if case == "csrf" else form_case(app, case)
print(json.dumps({"schema": "upgrade-anything/flask-wtf-behavior@1", "case": case, "result": result}, sort_keys=True))
