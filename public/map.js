const loadMap = () => {
    return new jsVectorMap({
        selector: '#map',
        map: 'world',
        series: {
            regions: [{
                attribute: 'fill',
                scale: {
                    visited: 'green',
                    notVisited: 'red',
                },
                values: {},
                legend: { title: 'Visited countries' },
            }],
        },
        onRegionClick: function (_, code) {
            const name = encodeURIComponent(this.regions[code]?.config.name || "");
            htmx.ajax(
                'GET',
                `/countries/${code}?name=${name}`,
                { target: '#country-details-dialog-content', swap: 'innerHTML' },
            ).then(
                () => {
                    const dialog = document.getElementById('country-details-dialog');

                    if (!dialog) {
                        console.error('Unable to locate dialog');
                        return;
                    }

                    dialog.showModal();
                }
            ).catch((error) => console.error(error));
        }
    });
};

const loadCountries = () => {
    const countriesData = document.getElementById('countries-list');

    if (!countriesData) {
        console.error('Countries list element not found');
        return null;
    }

    try {
        return JSON.parse(countriesData.textContent);
    } catch (error) {
        console.error('Error parsing countries data:', error);
        return null;
    }
};

const showCountries = (map, countriesData) => {
    if (!countriesData) {
        return;
    }

    setRegionValuesFromCountriesData(map, countriesData);
};

const registerListeners = (map) => {
    if (!map) {
        return;
    }

    document.addEventListener('countries_updated', (event) => {
        if (!event.detail || !Array.isArray(event.detail)) {
            console.error('Invalid event detail for CountriesUpdated event');
            return;
        }

        setRegionValuesFromCountriesData(map, event.detail);
    });
};

const setRegionValues = (map, values) => {
    map.series.regions[0]?.setValues(values);
};

const getStatusKeyFromVisitedBoolean = (isVisited) => isVisited ? 'visited' : 'notVisited';

const setRegionValuesFromCountriesData = (map, countriesData) => {
    setRegionValues(map, countriesData.reduce(
        (acc, country) => {
            acc[country.code] = getStatusKeyFromVisitedBoolean(country.is_visited);

            return acc;
        }, {}
    ));
};

const init = () => {
    const map = loadMap();
    const countriesData = loadCountries();

    showCountries(map, countriesData);
    registerListeners(map);
};

init();
