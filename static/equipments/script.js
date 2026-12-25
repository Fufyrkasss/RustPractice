const equipmentList = document.querySelector("#equipmentList");
const searchInput = document.querySelector("#searchInput");
const modal = document.querySelector(".modal");
const openButton = document.querySelector("#openModal");
const closeButton = document.querySelector(".modal-close");
const equipmentForm = document.querySelector("#equipmentForm");
const formError = document.querySelector("#formError");
const logoutButton = document.querySelector("#logoutButton");

let equipment = [];
let states = [];
let isAdmin = false;

const stateNames = {
    ok: "В строю",
    broken: "На ремонте",
    dead: "Списано"
};

function getStateValue(state) {
    if (!state) return "";

    const value = typeof state === "object" ? state.name : state;

    return String(value || "").toLowerCase();
}

function getStateLabel(state) {
    const value = getStateValue(state);

    return stateNames[value] || value;
}

function getObjectLabel(object, fields) {
    if (!object) return "—";

    for (const field of fields) {
        if (object[field] !== undefined && object[field] !== null) {
            return object[field];
        }
    }

    return object.id ?? "—";
}

async function getJson(url) {
    const response = await fetch(url);

    if (!response.ok) {
        throw new Error(`Ошибка запроса: ${url}`);
    }

    return response.json();
}

async function loadUser() {
    const user = await getJson("/me");

    isAdmin = user.role === "admin";
    openButton.hidden = !isAdmin;
}

async function loadEquipment() {
    equipment = await getJson("/get_all_equipment");
    renderEquipment();
}

function renderEquipment() {
    const search = searchInput.value.trim().toLowerCase();

    const filteredEquipment = equipment.filter(item =>
        String(item.id).toLowerCase().includes(search) ||
        String(item.model).toLowerCase().includes(search)
    );

    equipmentList.innerHTML = "";

    if (filteredEquipment.length === 0) {
        equipmentList.innerHTML =
            '<div class="empty-message">Оборудование не найдено</div>';
        return;
    }

    filteredEquipment.forEach(item => {
        const row = document.createElement("div");
        row.className = "equipment-row";

        const room = getObjectLabel(item.room, ["number"]);
        const bailee = getObjectLabel(item.bailee, ["name", "full_name"]);
        const currentState = getStateValue(item.state);

        let stateElement;

        if (isAdmin) {
            stateElement = document.createElement("select");
            stateElement.className = "state-select";

            states.forEach(state => {
                const option = document.createElement("option");

                option.value = getStateValue(state);
                option.textContent = getStateLabel(state);
                option.selected = option.value === currentState;

                stateElement.appendChild(option);
            });

            stateElement.addEventListener("change", async () => {
                await updateEquipmentState(item.id, stateElement.value);
            });
        } else {
            stateElement = document.createElement("span");
            stateElement.className = "state-text";
            stateElement.textContent = getStateLabel(item.state);
        }

        const idCell = document.createElement("span");
        idCell.textContent = item.id;

        const modelCell = document.createElement("span");
        modelCell.textContent = item.model;

        const roomCell = document.createElement("span");
        roomCell.textContent = room;

        const baileeCell = document.createElement("span");
        baileeCell.textContent = bailee;

        const stateCell = document.createElement("span");
        stateCell.appendChild(stateElement);

        row.append(
            idCell,
            modelCell,
            roomCell,
            baileeCell,
            stateCell
        );

        equipmentList.appendChild(row);
    });
}

async function loadFormData() {
    const [rooms, users, loadedStates] = await Promise.all([
        getJson("/get_all_rooms"),
        getJson("/get_all_equipment_users"),
        getJson("/get_all_states")
    ]);

    states = loadedStates;

    const roomSelect = equipmentForm.elements.room;
    const userSelect = equipmentForm.elements.bailee;
    const stateSelect = equipmentForm.elements.state;

    rooms.forEach(room => {
        const option = document.createElement("option");

        option.value = room.number;
        option.textContent = room.number;

        roomSelect.appendChild(option);
    });

    users.forEach(user => {
        const option = document.createElement("option");

        option.value = user.id;
        option.textContent = getObjectLabel(user, ["name", "full_name"]);

        userSelect.appendChild(option);
    });

    states.forEach(state => {
        const option = document.createElement("option");

        option.value = state.id;
        option.textContent = getStateLabel(state);

        stateSelect.appendChild(option);
    });
}

async function updateEquipmentState(id, state) {
    try {
        const response = await fetch("/update_equipment_state", {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify({ id, state })
        });

        if (!response.ok) {
            throw new Error("Не удалось изменить состояние");
        }

        await loadEquipment();
    } catch (error) {
        alert(error.message);
        await loadEquipment();
    }
}

openButton.addEventListener("click", () => {
    formError.textContent = "";
    modal.classList.add("active");
});

closeButton.addEventListener("click", () => {
    modal.classList.remove("active");
});

modal.addEventListener("click", event => {
    if (event.target === modal) {
        modal.classList.remove("active");
    }
});

document.addEventListener("keydown", event => {
    if (event.key === "Escape") {
        modal.classList.remove("active");
    }
});

searchInput.addEventListener("input", renderEquipment);

equipmentForm.addEventListener("submit", async event => {
    event.preventDefault();

    formError.textContent = "";

    const formData = new FormData(equipmentForm);

    const payload = {
        model: formData.get("model"),
        room: Number(formData.get("room")),
        bailee: Number(formData.get("bailee")),
        state: Number(formData.get("state"))
    };

    if (
        !payload.model.trim() ||
        !Number.isInteger(payload.room) ||
        !Number.isInteger(payload.bailee) ||
        !Number.isInteger(payload.state)
    ) {
        formError.textContent = "Заполните все поля";
        return;
    }

    try {
        const response = await fetch("/equipment", {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify(payload)
        });

        if (!response.ok) {
            throw new Error("Не удалось добавить оборудование");
        }

        equipmentForm.reset();
        modal.classList.remove("active");

        await loadEquipment();
    } catch (error) {
        formError.textContent = error.message;
        console.error(error);
    }
});

logoutButton.addEventListener("click", async () => {
    try {
        const response = await fetch("/logout", {
            method: "POST"
        });

        if (response.ok) {
            window.location.href = "/log_in";
        }
    } catch (error) {
        alert("Не удалось выйти из аккаунта");
    }
});

/* Запуск */

async function init() {
    try {
        await loadUser();

        if (isAdmin) {
            await loadFormData();
        }

        await loadEquipment();
    } catch (error) {
        equipmentList.innerHTML =
            '<div class="empty-message">Не удалось загрузить данные</div>';

        console.error(error);
    }
}

init();
lucide.createIcons();