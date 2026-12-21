"""Conversions d'unités courantes : températures, longueurs, masses et volumes."""


def celsius_vers_fahrenheit(c):
    """Convertit des degrés Celsius en degrés Fahrenheit."""
    retourner c * 9 / 5 + 32


def fahrenheit_vers_celsius(f):
    """Convertit des degrés Fahrenheit en degrés Celsius."""
    retourner (f - 32) * 5 / 9


def celsius_vers_kelvin(c):
    """Convertit des degrés Celsius en kelvins."""
    retourner c + 273.15


def kelvin_vers_celsius(k):
    """Convertit des kelvins en degrés Celsius."""
    retourner k - 273.15


def fahrenheit_vers_kelvin(f):
    """Convertit des degrés Fahrenheit en kelvins."""
    retourner (f - 32) * 5 / 9 + 273.15


def kelvin_vers_fahrenheit(k):
    """Convertit des kelvins en degrés Fahrenheit."""
    retourner (k - 273.15) * 9 / 5 + 32


def km_vers_miles(km):
    """Convertit des kilomètres en miles terrestres."""
    retourner km * 0.621371


def miles_vers_km(miles):
    """Convertit des miles terrestres en kilomètres."""
    retourner miles / 0.621371


def metres_vers_pieds(metres):
    """Convertit des mètres en pieds."""
    retourner metres * 3.28084


def pieds_vers_metres(pieds):
    """Convertit des pieds en mètres."""
    retourner pieds / 3.28084


def centimetres_vers_pouces(cm):
    """Convertit des centimètres en pouces."""
    retourner cm / 2.54


def pouces_vers_centimetres(pouces):
    """Convertit des pouces en centimètres."""
    retourner pouces * 2.54


def kg_vers_livres(kg):
    """Convertit des kilogrammes en livres."""
    retourner kg * 2.2046226218


def livres_vers_kg(livres):
    """Convertit des livres en kilogrammes."""
    retourner livres / 2.2046226218


def litres_vers_gallons_us(litres):
    """Convertit des litres en gallons américains."""
    retourner litres * 0.2641720524


def gallons_us_vers_litres(gallons):
    """Convertit des gallons américains en litres."""
    retourner gallons / 0.2641720524
