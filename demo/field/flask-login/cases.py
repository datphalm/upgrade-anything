"""Exercise public Flask-Login behavior with synthetic users and no cookie output."""

import json
import sys

from flask import Flask
from flask_login import (
    LoginManager, UserMixin, current_user, login_fresh, login_required,
    login_url, login_user, logout_user,
)


class User(UserMixin):
    id = "field-user"


def create_app():
    app = Flask(__name__)
    app.secret_key = "public-flask-login-field-fixture"
    manager = LoginManager(app)
    manager.login_view = "login"

    @manager.user_loader
    def load_user(identifier):
        return User() if identifier == User.id else None

    @app.route("/login")
    def login():
        login_user(User(), remember=True)
        return "logged in\n"

    @app.route("/logout")
    def logout():
        logout_user()
        return "logged out\n"

    @app.route("/private")
    @login_required
    def private():
        return {"user": current_user.get_id(), "fresh": login_fresh()}

    return app


def response_value(response):
    return {
        "status": response.status_code,
        "body": response.get_data(as_text=True),
        "content_type": response.headers.get("Content-Type"),
        "location": response.headers.get("Location"),
    }


def exercise(app, case):
    if case == "redirect":
        with app.test_request_context("/private?mode=full"):
            return {"url": login_url("login", "http://localhost/private?mode=full")}
    with app.test_client() as client:
        if case in ("authenticated", "logout", "remembered"):
            client.get("/login")
        if case == "logout":
            client.get("/logout")
        if case == "remembered":
            with client.session_transaction() as state:
                state.clear()
        response = client.get("/private")
        result = response_value(response)
        with client.session_transaction() as state:
            result["session_user"] = state.get("_user_id")
            result["session_fresh"] = state.get("_fresh")
        return result


def main():
    case = sys.argv[1]
    if case not in ("anonymous", "authenticated", "logout", "remembered", "redirect"):
        raise ValueError("unknown field case")
    print(json.dumps({
        "schema": "upgrade-anything/flask-login-behavior@1",
        "case": case, "result": exercise(create_app(), case),
    }, sort_keys=True))


if __name__ == "__main__":
    main()
