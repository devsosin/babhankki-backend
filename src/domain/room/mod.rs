mod entity;
mod dto {
    pub(super) mod selso {
        pub mod request;
    }

    pub(super) mod question {
        pub mod request;
        pub mod response;
    }

    pub(super) mod secret {
        pub mod request;
        pub mod response;
    }

    pub(super) mod request;
    pub(super) mod response;
}
mod handler;
mod repository;
mod usecase;

pub mod route;
