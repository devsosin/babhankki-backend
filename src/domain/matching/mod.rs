mod entity;
mod dto {
    pub mod queue {
        pub mod request;
        pub mod response;
    }
    pub mod group {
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
